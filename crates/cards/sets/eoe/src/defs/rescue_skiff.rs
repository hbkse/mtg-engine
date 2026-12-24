use crate::ids::RESCUE_SKIFF;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rescue Skiff: When this Spacecraft enters, return target creature or enchantment card from your graveyard to the battlefield.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 10+.)
// 10+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RESCUE_SKIFF, "Rescue Skiff", "{5}{W}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(5, 6)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_control()
                        .any_type(&[Creature, Enchantment]),
                )],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("When this Spacecraft enters, return target creature or enchantment card from your graveyard to the battlefield."),
        )
        .with_ability(Ability::station())
        .station_symbol(10, vec![Ability::Keyword(Keyword::Flying)], true)
}
