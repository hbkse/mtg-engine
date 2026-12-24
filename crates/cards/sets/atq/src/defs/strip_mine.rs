use crate::ids::STRIP_MINE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Strip Mine: {T}: Add {C}.
// {T}, Sacrifice this land: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::land(STRIP_MINE, "Strip Mine")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{T}, Sacrifice this land: Destroy target land."),
        )
}
