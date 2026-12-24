use crate::ids::RANGERS_OF_ITHILIEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rangers of Ithilien: Vigilance
// When this creature enters, gain control of up to one target creature with lesser power for as long as you control this creature. Then the Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RANGERS_OF_ITHILIEN,
        "Rangers of Ithilien",
        "{2}{U}{U}",
        &["Human", "Ranger"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Its power as the target is chosen, and again as the ability
            // resolves (608.2b).
            vec![
                TargetSpec::object(ObjectFilter::creature().max_power_amount(Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    -1,
                )))
                .optional(),
            ],
            Effect::seq(vec![
                // Rule 611.2b: the control lasts while you control this.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    }),
                },
                Effect::ring_tempts_you(),
            ]),
        )
        .with_text("When this creature enters, gain control of up to one target creature with lesser power for as long as you control this creature. Then the Ring tempts you."),
    )
}
