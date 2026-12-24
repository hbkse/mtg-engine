use crate::helpers::*;
use crate::ids::NAGA_FLESHCRAFTER;
use mtg_engine_core::ability::{Ability, CopyExceptions, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Naga Fleshcrafter: You may have this creature enter as a copy of any creature on the battlefield.
// Renew — {2}{U}, Exile this card from your graveyard: Put a +1/+1 counter on target nonlegendary creature you control. Each other creature you control becomes a copy of that creature until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAGA_FLESHCRAFTER,
        "Naga Fleshcrafter",
        "{3}{U}",
        &["Snake", "Shapeshifter"],
        0,
        0,
    )
    .with_ability(Ability::Static(StaticAbility::EntersAsCopy {
        of: ObjectFilter::creature(),
        except: CopyExceptions::default(),
        then: None,
    }))
    .with_ability(renew(
        "{2}{U}",
        vec![TargetSpec::object(
            creatures_you_control().not_supertype(Supertype::Legendary),
        )],
        Effect::seq(vec![
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
            Effect::BecomeCopy {
                what: Objects::Matching(creatures_you_control().other_than_target(0)),
                of: Objects::Target(0),
                except: CopyExceptions::default(),
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        ]),
        "Renew — {2}{U}, Exile this card from your graveyard: Put a +1/+1 counter on target nonlegendary creature you control. Each other creature you control becomes a copy of that creature until end of turn. Activate only as a sorcery.",
    ))
}
