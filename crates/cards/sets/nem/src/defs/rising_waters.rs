use crate::ids::RISING_WATERS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Rising Waters: Lands don't untap during their controllers' untap steps.
// At the beginning of each player's upkeep, that player untaps a land they control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RISING_WATERS, "Rising Waters", "{3}{U}")
        // Rule 502.3: they stay tapped in the untap step.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Triggering,
                        filter: ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .controlled_by(ControllerFilter::TriggeringPlayer)
                            .tapped(true),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }
                    .named("chosen"),
                    Effect::Untap(Objects::named("chosen")),
                ]),
            )
            .with_text(
                "At the beginning of each player's upkeep, that player untaps a land they control.",
            ),
        )
}
