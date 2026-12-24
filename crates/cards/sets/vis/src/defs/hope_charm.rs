use crate::ids::HOPE_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hope Charm: Choose one —
// • Target creature gains first strike until end of turn.
// • Target player gains 2 life.
// • Destroy target Aura.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOPE_CHARM, "Hope Charm", "{W}").modal(vec![
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
        ),
        (
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(2),
            },
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Aura"),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
