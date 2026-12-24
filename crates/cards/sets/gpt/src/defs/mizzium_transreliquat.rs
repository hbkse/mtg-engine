use crate::helpers::*;
use crate::ids::MIZZIUM_TRANSRELIQUAT;
use mtg_engine_core::ability::{Ability, CopyExceptions};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mizzium Transreliquat: {3}: This artifact becomes a copy of target artifact until end of turn.
// {1}{U}{R}: This artifact becomes a copy of target artifact, except it has this ability.
pub fn card() -> CardDefinition {
    let artifact = || TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact));
    CardDefinition::artifact(MIZZIUM_TRANSRELIQUAT, "Mizzium Transreliquat", "{3}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}")],
                vec![artifact()],
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions::default(),
                    keep_this_ability: false,
                    until_end_of_turn: true,
                },
            )
            .with_text("{3}: This artifact becomes a copy of target artifact until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}{R}")],
                vec![artifact()],
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions::default(),
                    keep_this_ability: true,
                    until_end_of_turn: false,
                },
            )
            .with_text("{1}{U}{R}: This artifact becomes a copy of target artifact, except it has this ability."),
        )
}
