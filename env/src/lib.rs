//! Bibliothèque d'environnement et de programmation génétique linéaire (LGP) sur 64 bits.
//!
//! Cette crate regroupe :
//! - l'interface [`Environment`] et son implémentation [`cartpole::CartPole`] ;
//! - le générateur pseudo-aléatoire déterministe [`pcgrng::PCGRng`] ;
//! - la représentation, le décodage et l'exécution des instructions ([`lgp_instruction`])
//!   et des programmes ([`lgp_program`]) ;
//! - l'opérateur de mutation binaire ([`mutation`]).

use rand::Rng;

pub mod cartpole;
pub mod lgp_instruction;
pub mod lgp_program;
pub mod mutation;
pub mod pcgrng;
pub mod train;

/// Récompense représentant la performance d'un [`lgp_program::Program`]
/// sur un pas de temps ou un épisode.
pub type Score = f32;

/// État courant d'un environnement, représenté par 4 valeurs flottantes.
pub type State = [f32; 4];

/// Interface générique d'un environnement d'apprentissage par renforcement.
pub trait Environment {
    /// Fait avancer l'environnement d'un pas de temps à partir d'une `action`.
    ///
    /// Retourne un triplet `(état, récompense, terminé)` où `terminé` vaut `true`
    /// lorsque l'épisode est fini.
    fn step<R: Rng>(&mut self, action: f32, rng: &mut R) -> (State, Score, bool);

    /// Réinitialise l'environnement dans un nouvel état initial tiré avec `rng`
    /// et retourne cet état.
    fn reset<R: Rng>(&mut self, rng: &mut R) -> State;
}
