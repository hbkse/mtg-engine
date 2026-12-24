use crate::helpers::*;
use crate::ids::FROST_TITAN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Frost Titan: Whenever this creature becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {2}.
// Whenever this creature enters or attacks, tap target permanent. It doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FROST_TITAN, "Frost Titan", "{4}{U}{U}", &["Giant"], 6, 6)
        .with_ability(
            Ability::triggered(
                Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
                },
            )
            .with_text("Whenever this creature becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {2}."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(ObjectFilter::permanent())],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    // Rules 502.3 / 611.2a.
                    Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                ]),
            )
            .with_text("Whenever this creature enters or attacks, tap target permanent. It doesn't untap during its controller's next untap step."),
        )
}
