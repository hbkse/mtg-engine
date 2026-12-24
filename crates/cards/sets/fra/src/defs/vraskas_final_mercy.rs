use crate::ids::VRASKAS_FINAL_MERCY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Vraska's Final Mercy: Choose one — • You lose 2 life. Destroy target creature or planeswalker. • You lose 2 life. Empower Jace 6. (Put six loyalty counters on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VRASKAS_FINAL_MERCY, "Vraska's Final Mercy", "{B}{B}").modal(vec![
        (
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::seq(vec![lose_life(2), Effect::Destroy(Objects::Target(0))]),
        ),
        (
            vec![],
            Effect::seq(vec![lose_life(2), Effect::empower_jace(6)]),
        ),
    ])
}

fn lose_life(n: i32) -> Effect {
    Effect::LoseLife {
        player: PlayerRef::Controller,
        amount: Amount::Fixed(n),
    }
}
