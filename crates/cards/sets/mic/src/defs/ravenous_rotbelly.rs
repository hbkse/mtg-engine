use crate::ids::RAVENOUS_ROTBELLY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ravenous Rotbelly: When this creature enters, you may sacrifice up to three Zombies. When you sacrifice one or more Zombies this way, each opponent sacrifices that many creatures of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_ROTBELLY,
        "Ravenous Rotbelly",
        "{4}{B}",
        &["Zombie", "Horror"],
        4,
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent().subtype("Zombie").you_control(),
                count: Amount::Fixed(3),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("sacrificed"),
                    n: 1,
                },
                // Rule 603.12.
                Effect::ReflexiveTrigger {
                    targets: vec![],
                    effect: Box::new(Effect::PlayerSacrifices {
                        player: PlayerRef::EachOpponent,
                        filter: ObjectFilter::creature(),
                        count: Amount::named("sacrificed"),
                    }),
                },
            ),
        ]))
        .with_text("When this creature enters, you may sacrifice up to three Zombies. When you sacrifice one or more Zombies this way, each opponent sacrifices that many creatures of their choice."),
    )
}
