from qiskit import QuantumCircuit
from dataclasses import dataclass
from qharness import _core 

@dataclass
class GateOp:
    gate: str
    qubits: list[int]

@dataclass
class Circuit:
    num_qubits: int
    circ: list[GateOp]

def main():
    qc = QuantumCircuit(2);
    qc.h(0)
    qc.h(1)
    qc.x(0)
    qc.x(1)
    qc.cx(0,1)

    qharness_parse_circuit(qc)

def qharness_run_circuit(circ: Circuit):
    #Take in a quantum circuit passing to our backend
    #Pass the circuit to the rust backend
    print(circ)


def qharness_parse_circuit(qc: QuantumCircuit):
    #Processes the circuit to fit our backend's data type
    qubits = qc.num_qubits
    _core.parse_circuit(qubits, qc.data) # go to parse circuit in rust - need to addjust the RawInst to fit a CircuitInstruction

    print("Great success")

main()
