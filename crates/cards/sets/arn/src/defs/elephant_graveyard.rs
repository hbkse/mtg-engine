use crate::ids::ELEPHANT_GRAVEYARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elephant Graveyard: {T}: Add {C}.
// {T}: Regenerate target Elephant.
pub fn card() -> CardDefinition {
    CardDefinition::land(ELEPHANT_GRAVEYARD, "Elephant Graveyard")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Elephant"),
                )],
                Effect::regenerate(Objects::Target(0)),
            )
            .with_text("{T}: Regenerate target Elephant."),
        )
}
