//! Capa de acceso a datos (DAO) sobre MariaDB.
//!
//! Traduce `PersistenciaException` y todas las interfaces e implementaciones
//! DAO del proyecto Java.

pub mod clinica_dao;
pub mod clinica_dao_impl;
pub mod dentista_dao;
pub mod dentista_dao_impl;
pub mod paciente_dao;
pub mod paciente_dao_impl;
pub mod persistencia_exception;
pub mod sql_util;
pub mod trabajador_dao;
pub mod trabajador_dao_impl;
pub mod trabajo_dental_dao;
pub mod trabajo_dental_dao_impl;

pub use clinica_dao::ClinicaDao;
pub use clinica_dao_impl::ClinicaDaoImpl;
pub use dentista_dao::DentistaDao;
pub use dentista_dao_impl::DentistaDaoImpl;
pub use paciente_dao::PacienteDao;
pub use paciente_dao_impl::PacienteDaoImpl;
pub use persistencia_exception::PersistenciaError;
pub use trabajador_dao::TrabajadorDao;
pub use trabajador_dao_impl::TrabajadorDaoImpl;
pub use trabajo_dental_dao::TrabajoDentalDao;
pub use trabajo_dental_dao_impl::TrabajoDentalDaoImpl;
