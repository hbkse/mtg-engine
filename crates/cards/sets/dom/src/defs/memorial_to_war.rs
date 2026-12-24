use crate::helpers::*;
use crate::ids::MEMORIAL_TO_WAR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Red;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Memorial to War: This land enters tapped.
// {T}: Add {R}.
// {4}{R}, {T}, Sacrifice this land: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::land(MEMORIAL_TO_WAR, "Memorial to War")
        .with_ability(Ability::enters_tapped())
        .with_ability(tap_mana_ability(Effect::add_mana(Red)))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{R}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{4}{R}, {T}, Sacrifice this land: Destroy target land."),
        )
}
