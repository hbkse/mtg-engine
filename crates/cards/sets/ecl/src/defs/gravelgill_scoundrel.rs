use crate::helpers::*;
use crate::ids::GRAVELGILL_SCOUNDREL;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Gravelgill Scoundrel: Vigilance
// Whenever this creature attacks, you may tap another untapped creature you control. If you do, this creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    let untapped = creatures_you_control().tapped(false).other();
    CardDefinition::creature(
        GRAVELGILL_SCOUNDREL,
        "Gravelgill Scoundrel",
        "{1}{U}",
        &["Merfolk", "Rogue"],
        1,
        3,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rule 118.3: the tapping can be done only with another
            // untapped creature to tap.
            Effect::when(
                you_control_one(untapped.clone()),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            add_to_chosen: false,
                            chooser: PlayerRef::Controller,
                            filter: untapped,
                            count: mtg_engine_core::effect::Amount::Fixed(1),
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }
                        .named("chosen"),
                        Effect::Tap(Objects::named("chosen")),
                        Effect::restrict(Objects::This, Restriction::CantBeBlocked),
                    ])),
                },
            ),
        )
        .with_text("Whenever this creature attacks, you may tap another untapped creature you control. If you do, this creature can't be blocked this turn."),
    )
}
