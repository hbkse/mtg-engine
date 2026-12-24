use crate::ids::ARBALEST_ELITE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arbalest Elite: {2}{W}, {T}: This creature deals 3 damage to target attacking or blocking creature. This creature doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARBALEST_ELITE,
        "Arbalest Elite",
        "{2}{W}{W}",
        &["Human", "Archer"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(ManaCost::parse("{2}{W}").unwrap()), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::seq(vec![
                Effect::damage(3, 0),
                // Rule 611.2a: "your next untap step".
                Effect::doesnt_untap_during_next_untap_step(
                    Objects::This,
                    Some(PlayerRef::Controller),
                ),
            ]),
        )
        .with_text("{2}{W}, {T}: This creature deals 3 damage to target attacking or blocking creature. This creature doesn't untap during your next untap step."),
    )
}
