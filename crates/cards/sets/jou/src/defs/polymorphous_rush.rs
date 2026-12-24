use crate::helpers::*;
use crate::ids::POLYMORPHOUS_RUSH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Polymorphous Rush: Strive — This spell costs {1}{U} more to cast for each target beyond the first.
// Choose a creature on the battlefield. Any number of target creatures you control each become a copy of that creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(POLYMORPHOUS_RUSH, "Polymorphous Rush", "{2}{U}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{1}{U}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().you_control().any_number()],
            Effect::seq(vec![
                // Not targeted (ruling): chosen as it resolves, it may be one
                // of the targets.
                Effect::choose_objects(PlayerRef::Controller, ObjectFilter::creature(), 1)
                    .named("chosen"),
                Effect::BecomeCopy {
                    what: Objects::EachTarget,
                    of: Objects::named("chosen"),
                    except: Default::default(),
                    keep_this_ability: false,
                    until_end_of_turn: true,
                },
            ]),
        )
}
