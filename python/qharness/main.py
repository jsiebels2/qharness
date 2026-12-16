from qiskit import QuantumCircuit
from qharness import _core 

def main():
    qc = QuantumCircuit(2);
    qc.h(0)
    qc.h(1)
    qc.x(0)
    qc.x(1)
    qc.cx(0,1)

    qharness_parse_circuit(qc)

def qharness_parse_circuit(qc: QuantumCircuit):
    qubits = qc.num_qubits
    rawInst = [
            (ci.name, 
             [qc.find_bit(q).index for q in ci.qubits], 
             [float(p) for p in ci.params],
             ci.params ) for ci in qc.data
        ]
    _core.parse_circuit(qubits, rawInst) 

main()
