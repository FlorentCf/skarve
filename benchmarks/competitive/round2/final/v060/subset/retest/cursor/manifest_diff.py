"""Supplementary source-only comparison to the approved version. No package is built."""
import subprocess
import tomllib

from revision import HERE,BASE,SHA
import version060 as inventory


def read(ref,path):
    return subprocess.check_output(["git","show",f"{ref}:{path}"],cwd=HERE)


def crates(ref,path):
    data = tomllib.loads(read(ref,path).decode())
    return {(r["name"],r["version"],r["source"],r["checksum"])
            for r in data["package"] if "source" in r}


def compare():
    if inventory.SHA!=SHA or not inventory.consistent(inventory.inventory()):
        raise ValueError("Wrong release identity")
    package = ["Cargo.toml","Cargo.lock","bindings/python/pyproject.toml",
               "bindings/node/package.json","bindings/node/package-lock.json"]
    requirements = ["benchmarks/requirements.txt","scripts/packaging-requirements.txt",
                    "scripts/test-requirements.txt","scripts/wheel-requirements.txt"]
    for path in package+requirements:
        before,after = read(BASE,path),read(SHA,path)
        expected = 0 if path in requirements else 2 if path.endswith("package-lock.json") else 1
        if before.count(b'"0.5.0"')!=expected or before.replace(b'"0.5.0"',b'"0.6.0"')!=after:
            raise ValueError("Review manifest changes in "+path)
    engine = crates(SHA,"Cargo.lock")
    if engine!=crates(BASE,"Cargo.lock"):
        raise ValueError("Changed external crate set")
    lock = "examples/rust-consumer/Cargo.lock"
    old,new = crates(BASE,lock),crates(SHA,lock)
    if old-new or not (new-old)<=engine:
        raise ValueError("Unexpected change in the example consumer")
    return dict(release_manifests=len(package),requirements_files=len(requirements),external_crates=len(engine),
                example_before=len(old),example_now=len(new),already_in_engine=len(new-old))


if __name__=="__main__":
    print(compare())
