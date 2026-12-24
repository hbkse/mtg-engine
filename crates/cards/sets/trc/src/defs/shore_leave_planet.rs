use crate::helpers::*;
use crate::ids::SHORE_LEAVE_PLANET;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Shore Leave Planet: This land enters tapped.
// {T}: Add {U}.
// {4}{U}: This land becomes a copy of target creature you control until end of turn, except it isn't legendary and it's a Robot artifact in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::land(SHORE_LEAVE_PLANET, "Shore Leave Planet")
        .with_subtypes(&["Planet"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Blue))
        .with_ability(
            Ability::activated(
                vec![mana("{4}{U}")],
                vec![TargetSpec::creature().you_control()],
                // Rule 707.9b: the exceptions are part of its copiable
                // values.
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions {
                        not_legendary: true,
                        add_types: vec![CardType::Artifact],
                        add_subtypes: vec!["Robot".into()],
                        ..Default::default()
                    },
                    keep_this_ability: false,
                    until_end_of_turn: true,
                },
            )
            .with_text("{4}{U}: This land becomes a copy of target creature you control until end of turn, except it isn't legendary and it's a Robot artifact in addition to its other types."),
        )
}
