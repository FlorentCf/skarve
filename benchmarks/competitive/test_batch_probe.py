from collections import Counter
import unittest

import batch_probe as probe


class Design(unittest.TestCase):
    def test_rounds_and_reuse(self):
        plan=list(probe.schedule())
        self.assertEqual(len(plan),5376)
        self.assertEqual(probe.indices("single",64),[0]*64)
        self.assertEqual(probe.indices("cycle",6),[1,6,0,10,1,6])
        self.assertEqual(probe.indices("prefix",256),list(range(256)))
        self.assertRaises(ValueError,probe.indices,"unknown",12)
        for rep in range(14):
            rows=[r for r in plan if r[0]==rep]
            self.assertEqual(len(set((p,n,f,c) for i,j,p,n,k,f,c in rows)),384)
            self.assertEqual(set(Counter(r[1] for r in rows).values()),{4})
            self.assertEqual([r[4] for r in rows],list(range(4))*96)
        self.assertNotEqual(plan[0][2:],plan[384][2:])

    def test_reference(self):
        receipt=probe.read_json(probe.ROOT/"data/definitions/footprint.json")
        self.assertEqual(len(receipt),96)
        for item in receipt:
            n=item["count"]
            kind=item["pattern"]
            self.assertEqual(item["assignment"],probe.assignment(kind,n))
            if kind=="prefix" and n in (16,32,64,128,256):
                self.assertEqual(item["reference"],probe.REFERENCE["sizes"][f"stores_{n}"]["answers"])
