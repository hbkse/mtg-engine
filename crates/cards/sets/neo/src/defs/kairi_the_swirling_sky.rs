use crate::helpers::*;
use crate::ids::KAIRI_THE_SWIRLING_SKY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{TargetSpec, Together};

// Kairi, the Swirling Sky: Flying, ward {3}
// When Kairi dies, choose one —
// • Return any number of target nonland permanents with total mana value 6 or less to their owners' hands.
// • Mill six cards, then return up to two instant and/or sorcery cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAIRI_THE_SWIRLING_SKY,
        "Kairi, the Swirling Sky",
        "{4}{U}{U}",
        &["Dragon", "Spirit"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("{3}", 0))
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_dies(),
            None,
            vec![
                (
                    vec![TargetSpec::object(nonland_permanent())
                        .any_number()
                        .together(Together::TotalManaValueAtMost(Amount::Fixed(6)))],
                    Effect::ReturnToHand(Objects::EachTarget),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::Mill {
                            player: PlayerRef::Controller,
                            count: Amount::Fixed(6),
                        },
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::Graveyard,
                            filter: instant_or_sorcery_in_your_graveyard(),
                            min: 0,
                            max: 2,
                            destination: CardDestination::Hand,
                            rest: RestDestination::Stay,
                            together: vec![],
                        },
                    ]),
                ),
            ],
            false,
        )
        .with_text("When Kairi dies, choose one —\n• Return any number of target nonland permanents with total mana value 6 or less to their owners' hands.\n• Mill six cards, then return up to two instant and/or sorcery cards from your graveyard to your hand."),
    )
}
