use crate::helpers::*;
use crate::ids::THESPIANS_STAGE;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thespian's Stage: {T}: Add {C}.
// {2}, {T}: This land becomes a copy of target land, except it has this ability.
pub fn card() -> CardDefinition {
    CardDefinition::land(THESPIANS_STAGE, "Thespian's Stage")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: CopyExceptions::default(),
                    keep_this_ability: true,
                    until_end_of_turn: false,
                },
            )
            .with_text(
                "{2}, {T}: This land becomes a copy of target land, except it has this ability.",
            ),
        )
}
