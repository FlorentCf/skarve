//! A bounded, trusted tile expression language. No source-sized derived arrays.
use crate::model::{Band, Raster, check_cancel};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, sync::atomic::AtomicBool};

#[derive(Clone, Deserialize, Serialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Expr {
    Band { band: usize },
    Constant { value: f64 },
    Add { left: Box<Expr>, right: Box<Expr> },
    Subtract { left: Box<Expr>, right: Box<Expr> },
    Multiply { left: Box<Expr>, right: Box<Expr> },
    Divide { left: Box<Expr>, right: Box<Expr> },
    NormalizedDifference { left: Box<Expr>, right: Box<Expr> },
    Greater { left: Box<Expr>, right: Box<Expr> },
    GreaterEqual { left: Box<Expr>, right: Box<Expr> },
    Less { left: Box<Expr>, right: Box<Expr> },
    And { left: Box<Expr>, right: Box<Expr> },
    Valid { input: Box<Expr> },
}
impl Expr {
    fn children(&self) -> Vec<&Expr> {
        match self {
            Self::Band { .. } | Self::Constant { .. } => vec![],
            Self::Valid { input } => vec![input],
            Self::Add { left, right }
            | Self::Subtract { left, right }
            | Self::Multiply { left, right }
            | Self::Divide { left, right }
            | Self::NormalizedDifference { left, right }
            | Self::Greater { left, right }
            | Self::GreaterEqual { left, right }
            | Self::Less { left, right }
            | Self::And { left, right } => vec![left, right],
        }
    }
    pub fn validate(&self, band_count: usize) -> Result<Vec<usize>> {
        let mut stack = vec![(self, 1)];
        let mut nodes = 0;
        let mut bands = BTreeSet::new();
        while let Some((node, depth)) = stack.pop() {
            nodes += 1;
            ensure!(
                nodes <= 64 && depth <= 12,
                "expression complexity budget exceeded"
            );
            match node {
                Self::Band { band } => {
                    ensure!(*band < band_count, "expression band out of range");
                    bands.insert(*band);
                }
                Self::Constant { value } => {
                    ensure!(value.is_finite(), "nonfinite expression constant")
                }
                _ => (),
            }
            stack.extend(node.children().into_iter().map(|c| (c, depth + 1)));
        }
        Ok(bands.into_iter().collect())
    }
    /// A mask-only caller may reuse these admission bytes within one source
    /// window. The caller reserves the payload and Vec header before reading.
    pub(crate) fn evaluate_mask(
        &self,
        raster: &Raster,
        mapping: &[usize],
        cancel: &AtomicBool,
    ) -> Result<Vec<u8>> {
        check_cancel(cancel)?;
        let count = raster.grid.cells()?;
        let prog = CompiledExpr::compile(self, raster, mapping);
        let mut mask = vec![0u8; count];
        let mut vals = [0.0f64; 256];
        let mut oks = [0u8; 256];
        let mut base = 0usize;
        while base < count {
            if base & 4095 == 0 {
                check_cancel(cancel)?;
            }
            let len = (count - base).min(256);
            prog.eval_block(raster, base, len, &mut vals[..len], &mut oks[..len]);
            let dst = &mut mask[base..base + len];
            for k in 0..len {
                dst[k] = u8::from(oks[k] != 0 && vals[k] != 0.0);
            }
            base += len;
        }
        Ok(mask)
    }
    pub fn evaluate(
        &self,
        mask: Option<&Expr>,
        raster: &Raster,
        mapping: &[usize],
        cancel: &AtomicBool,
    ) -> Result<Band> {
        check_cancel(cancel)?;
        let count = raster.grid.cells()?;
        let prog = CompiledExpr::compile(self, raster, mapping);
        let mask_prog = mask.map(|m| CompiledExpr::compile(m, raster, mapping));
        let mut values = vec![0.0f64; count];
        let mut valid = vec![false; count];
        let mut vals = [0.0f64; 256];
        let mut oks = [0u8; 256];
        let mut m_vals = [0.0f64; 256];
        let mut m_oks = [0u8; 256];
        let mut base = 0usize;
        while base < count {
            if base & 4095 == 0 {
                check_cancel(cancel)?;
            }
            let len = (count - base).min(256);
            prog.eval_block(raster, base, len, &mut vals[..len], &mut oks[..len]);
            if let Some(mp) = &mask_prog {
                mp.eval_block(raster, base, len, &mut m_vals[..len], &mut m_oks[..len]);
                for k in 0..len {
                    if m_oks[k] == 0 || m_vals[k] == 0.0 {
                        oks[k] = 0;
                    }
                }
            }
            let v_dst = &mut values[base..base + len];
            let ok_dst = &mut valid[base..base + len];
            for k in 0..len {
                let is_ok = oks[k] != 0;
                v_dst[k] = if is_ok { vals[k] } else { 0.0 };
                ok_dst[k] = is_ok;
            }
            base += len;
        }
        Ok(Band {
            values,
            valid,
            unit: None,
        })
    }
}

#[derive(Clone, Copy)]
enum RpnOp {
    LoadBand(usize),
    InvalidBand,
    LoadConst(f64),
    Valid,
    Add,
    Sub,
    Mul,
    Div,
    NormDiff,
    Gt,
    Ge,
    Lt,
    And,
}

struct CompiledExpr {
    ops: Vec<RpnOp>,
}

impl CompiledExpr {
    fn compile(expr: &Expr, raster: &Raster, mapping: &[usize]) -> Self {
        let mut ops = Vec::with_capacity(16);
        Self::emit(expr, raster, mapping, &mut ops);
        Self { ops }
    }

    fn emit(expr: &Expr, raster: &Raster, mapping: &[usize], ops: &mut Vec<RpnOp>) {
        match expr {
            Expr::Band { band } => {
                if let Some(pos) = mapping
                    .iter()
                    .position(|v| v == band)
                    .filter(|&p| p < raster.bands.len())
                {
                    ops.push(RpnOp::LoadBand(pos));
                } else {
                    ops.push(RpnOp::InvalidBand);
                }
            }
            Expr::Constant { value } => {
                if value.is_finite() {
                    ops.push(RpnOp::LoadConst(*value));
                } else {
                    ops.push(RpnOp::InvalidBand);
                }
            }
            Expr::Valid { input } => {
                Self::emit(input, raster, mapping, ops);
                ops.push(RpnOp::Valid);
            }
            Expr::Add { left, right } => {
                Self::emit(left, raster, mapping, ops);
                Self::emit(right, raster, mapping, ops);
                ops.push(RpnOp::Add);
            }
            Expr::Subtract { left, right } => {
                Self::emit(left, raster, mapping, ops);
                Self::emit(right, raster, mapping, ops);
                ops.push(RpnOp::Sub);
            }
            Expr::Multiply { left, right } => {
                Self::emit(left, raster, mapping, ops);
                Self::emit(right, raster, mapping, ops);
                ops.push(RpnOp::Mul);
            }
            Expr::Divide { left, right } => {
                Self::emit(left, raster, mapping, ops);
                Self::emit(right, raster, mapping, ops);
                ops.push(RpnOp::Div);
            }
            Expr::NormalizedDifference { left, right } => {
                Self::emit(left, raster, mapping, ops);
                Self::emit(right, raster, mapping, ops);
                ops.push(RpnOp::NormDiff);
            }
            Expr::Greater { left, right } => {
                Self::emit(left, raster, mapping, ops);
                Self::emit(right, raster, mapping, ops);
                ops.push(RpnOp::Gt);
            }
            Expr::GreaterEqual { left, right } => {
                Self::emit(left, raster, mapping, ops);
                Self::emit(right, raster, mapping, ops);
                ops.push(RpnOp::Ge);
            }
            Expr::Less { left, right } => {
                Self::emit(left, raster, mapping, ops);
                Self::emit(right, raster, mapping, ops);
                ops.push(RpnOp::Lt);
            }
            Expr::And { left, right } => {
                Self::emit(left, raster, mapping, ops);
                Self::emit(right, raster, mapping, ops);
                ops.push(RpnOp::And);
            }
        }
    }

    fn eval_block(
        &self,
        raster: &Raster,
        base: usize,
        len: usize,
        out_vals: &mut [f64],
        out_oks: &mut [u8],
    ) {
        // Max AST depth <= 12 (nodes <= 64); 16 stack registers always suffice.
        let mut v_stack = [[0.0f64; 256]; 16];
        let mut o_stack = [[0u8; 256]; 16];
        let mut sp = 0usize;
        for &op in &self.ops {
            match op {
                RpnOp::LoadBand(pos) => {
                    let b = &raster.bands[pos];
                    let vs = &b.values[base..base + len];
                    let oks = &b.valid[base..base + len];
                    let dv = &mut v_stack[sp][..len];
                    let do_ = &mut o_stack[sp][..len];
                    dv.copy_from_slice(vs);
                    for k in 0..len {
                        do_[k] = u8::from(oks[k] && vs[k].is_finite());
                    }
                    sp += 1;
                }
                RpnOp::InvalidBand => {
                    v_stack[sp][..len].fill(0.0);
                    o_stack[sp][..len].fill(0);
                    sp += 1;
                }
                RpnOp::LoadConst(c) => {
                    v_stack[sp][..len].fill(c);
                    o_stack[sp][..len].fill(1);
                    sp += 1;
                }
                RpnOp::Valid => {
                    let top = sp - 1;
                    let dv = &mut v_stack[top][..len];
                    let do_ = &mut o_stack[top][..len];
                    for k in 0..len {
                        dv[k] = if do_[k] != 0 { 1.0 } else { 0.0 };
                        do_[k] = 1;
                    }
                }
                RpnOp::Add => {
                    sp -= 1;
                    let (left_s, right_s) = v_stack.split_at_mut(sp);
                    let (lo_s, ro_s) = o_stack.split_at_mut(sp);
                    let lv = &mut left_s[sp - 1][..len];
                    let rv = &right_s[0][..len];
                    let lo = &mut lo_s[sp - 1][..len];
                    let ro = &ro_s[0][..len];
                    for k in 0..len {
                        let r = lv[k] + rv[k];
                        let ok = (lo[k] & ro[k]) != 0 && r.is_finite();
                        lv[k] = r;
                        lo[k] = u8::from(ok);
                    }
                }
                RpnOp::Sub => {
                    sp -= 1;
                    let (left_s, right_s) = v_stack.split_at_mut(sp);
                    let (lo_s, ro_s) = o_stack.split_at_mut(sp);
                    let lv = &mut left_s[sp - 1][..len];
                    let rv = &right_s[0][..len];
                    let lo = &mut lo_s[sp - 1][..len];
                    let ro = &ro_s[0][..len];
                    for k in 0..len {
                        let r = lv[k] - rv[k];
                        let ok = (lo[k] & ro[k]) != 0 && r.is_finite();
                        lv[k] = r;
                        lo[k] = u8::from(ok);
                    }
                }
                RpnOp::Mul => {
                    sp -= 1;
                    let (left_s, right_s) = v_stack.split_at_mut(sp);
                    let (lo_s, ro_s) = o_stack.split_at_mut(sp);
                    let lv = &mut left_s[sp - 1][..len];
                    let rv = &right_s[0][..len];
                    let lo = &mut lo_s[sp - 1][..len];
                    let ro = &ro_s[0][..len];
                    for k in 0..len {
                        let r = lv[k] * rv[k];
                        let ok = (lo[k] & ro[k]) != 0 && r.is_finite();
                        lv[k] = r;
                        lo[k] = u8::from(ok);
                    }
                }
                RpnOp::Div => {
                    sp -= 1;
                    let (left_s, right_s) = v_stack.split_at_mut(sp);
                    let (lo_s, ro_s) = o_stack.split_at_mut(sp);
                    let lv = &mut left_s[sp - 1][..len];
                    let rv = &right_s[0][..len];
                    let lo = &mut lo_s[sp - 1][..len];
                    let ro = &ro_s[0][..len];
                    for k in 0..len {
                        if (lo[k] & ro[k]) != 0 && rv[k] != 0.0 {
                            let r = lv[k] / rv[k];
                            lv[k] = r;
                            lo[k] = u8::from(r.is_finite());
                        } else {
                            lo[k] = 0;
                        }
                    }
                }
                RpnOp::NormDiff => {
                    sp -= 1;
                    let (left_s, right_s) = v_stack.split_at_mut(sp);
                    let (lo_s, ro_s) = o_stack.split_at_mut(sp);
                    let lv = &mut left_s[sp - 1][..len];
                    let rv = &right_s[0][..len];
                    let lo = &mut lo_s[sp - 1][..len];
                    let ro = &ro_s[0][..len];
                    for k in 0..len {
                        if (lo[k] & ro[k]) != 0 {
                            let scale = lv[k].abs().max(rv[k].abs());
                            if scale != 0.0 {
                                let a = lv[k] / scale;
                                let b = rv[k] / scale;
                                let denom = a + b;
                                if denom != 0.0 {
                                    let r = (a - b) / denom;
                                    lv[k] = r;
                                    lo[k] = u8::from(r.is_finite());
                                } else {
                                    lo[k] = 0;
                                }
                            } else {
                                lo[k] = 0;
                            }
                        } else {
                            lo[k] = 0;
                        }
                    }
                }
                RpnOp::Gt => {
                    sp -= 1;
                    let (left_s, right_s) = v_stack.split_at_mut(sp);
                    let (lo_s, ro_s) = o_stack.split_at_mut(sp);
                    let lv = &mut left_s[sp - 1][..len];
                    let rv = &right_s[0][..len];
                    let lo = &mut lo_s[sp - 1][..len];
                    let ro = &ro_s[0][..len];
                    for k in 0..len {
                        lo[k] &= ro[k];
                        lv[k] = if lv[k] > rv[k] { 1.0 } else { 0.0 };
                    }
                }
                RpnOp::Ge => {
                    sp -= 1;
                    let (left_s, right_s) = v_stack.split_at_mut(sp);
                    let (lo_s, ro_s) = o_stack.split_at_mut(sp);
                    let lv = &mut left_s[sp - 1][..len];
                    let rv = &right_s[0][..len];
                    let lo = &mut lo_s[sp - 1][..len];
                    let ro = &ro_s[0][..len];
                    for k in 0..len {
                        lo[k] &= ro[k];
                        lv[k] = if lv[k] >= rv[k] { 1.0 } else { 0.0 };
                    }
                }
                RpnOp::Lt => {
                    sp -= 1;
                    let (left_s, right_s) = v_stack.split_at_mut(sp);
                    let (lo_s, ro_s) = o_stack.split_at_mut(sp);
                    let lv = &mut left_s[sp - 1][..len];
                    let rv = &right_s[0][..len];
                    let lo = &mut lo_s[sp - 1][..len];
                    let ro = &ro_s[0][..len];
                    for k in 0..len {
                        lo[k] &= ro[k];
                        lv[k] = if lv[k] < rv[k] { 1.0 } else { 0.0 };
                    }
                }
                RpnOp::And => {
                    sp -= 1;
                    let (left_s, right_s) = v_stack.split_at_mut(sp);
                    let (lo_s, ro_s) = o_stack.split_at_mut(sp);
                    let lv = &mut left_s[sp - 1][..len];
                    let rv = &right_s[0][..len];
                    let lo = &mut lo_s[sp - 1][..len];
                    let ro = &ro_s[0][..len];
                    for k in 0..len {
                        lo[k] &= ro[k];
                        lv[k] = if lv[k] != 0.0 && rv[k] != 0.0 {
                            1.0
                        } else {
                            0.0
                        };
                    }
                }
            }
        }
        if sp > 0 {
            out_vals.copy_from_slice(&v_stack[0][..len]);
            out_oks.copy_from_slice(&o_stack[0][..len]);
        } else {
            out_vals.fill(0.0);
            out_oks.fill(0);
        }
    }
}
