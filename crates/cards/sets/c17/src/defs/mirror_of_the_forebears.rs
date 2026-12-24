use crate::helpers::*;
use crate::ids::MIRROR_OF_THE_FOREBEARS;
use mtg_engine_core::ability::{Ability, CopyExceptions, EnterChoiceKind};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Mirror of the Forebears: As this artifact enters, choose a creature type.
// {1}: Until end of turn, this artifact becomes a copy of target creature you control of the chosen type, except it's an artifact in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIRROR_OF_THE_FOREBEARS, "Mirror of the Forebears", "{2}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![TargetSpec::object(creatures_you_control().chosen_type())],
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions {
                        add_types: vec![CardType::Artifact],
                        ..Default::default()
                    },
                    keep_this_ability: false,
                    until_end_of_turn: true,
                },
            )
            .with_text("{1}: Until end of turn, this artifact becomes a copy of target creature you control of the chosen type, except it's an artifact in addition to its other types."),
        )
}
