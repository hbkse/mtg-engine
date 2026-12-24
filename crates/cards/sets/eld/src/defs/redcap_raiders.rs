use crate::helpers::*;
use crate::ids::REDCAP_RAIDERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Redcap Raiders: Whenever this creature attacks, you may tap an untapped non-Human creature you control. If you do, this creature gets +1/+1 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    let untapped = creatures_you_control().tapped(false).not_subtype("Human");
    CardDefinition::creature(
        REDCAP_RAIDERS,
        "Redcap Raiders",
        "{2}{R}",
        &["Goblin", "Warrior"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            // Rule 118.3: the tapping needs an untapped creature to tap.
            Effect::when(
                you_control_one(untapped.clone()),
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChooseObjects {
                            add_to_chosen: false,
                            chooser: PlayerRef::Controller,
                            filter: untapped,
                            count: Amount::Fixed(1),
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }.named("chosen"),
                        Effect::Tap(Objects::named("chosen")),
                        Effect::pump_self(1, 1),
                        Effect::gain_keyword(Objects::This, Keyword::Trample),
                    ])),
                },
            ),
        )
        .with_text("Whenever this creature attacks, you may tap an untapped non-Human creature you control. If you do, this creature gets +1/+1 and gains trample until end of turn."),
    )
}
