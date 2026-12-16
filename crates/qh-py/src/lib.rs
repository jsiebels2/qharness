use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use qh_ir::circuit::{Circuit, Gate};
use qh_res::results::write_parsed_circuit;

// need to addjust the RawInst to fit a CircuitInstruction
type RawInst = (String, Vec<usize>, Vec<usize>, Vec<usize>);

#[pyfunction]
fn parse_circuit(n_qubits: usize, instruction: Vec<RawInst>) -> PyResult<usize> {
    let mut c = Circuit::new(n_qubits);
    for (name, qubits, _clbits, _params) in instruction {
        if qubits.iter().any(|&q| q >= n_qubits) {
            return Err(PyValueError::new_err(format!("{name}: qubit out of range")));
        }
        c.push(Gate {
            gate: name,
            qubits: qubits,
        });
    }
    write_parsed_circuit(c);
    Ok(1)
}

#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(parse_circuit, m)?)?;
    Ok(())
}
