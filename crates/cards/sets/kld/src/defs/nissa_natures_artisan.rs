use crate::helpers::*;
use crate::ids::NISSA_NATURES_ARTISAN;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Nissa, Nature's Artisan: +3: You gain 3 life.
// −4: Reveal the top two cards of your library. Put all land cards from among them onto the battlefield and the rest into your hand.
// −12: Creatures you control get +5/+5 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        NISSA_NATURES_ARTISAN,
        "Nissa, Nature's Artisan",
        "{4}{G}{G}",
        "Nissa",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(3, vec![], Effect::gain_life(3)).with_text("+3: You gain 3 life."),
    )
    .with_ability(
        Ability::loyalty(
            -4,
            vec![],
            // Rule 608.2d: "all" the lands, no choice.
            Effect::seq(vec![
                Effect::reveal_top(Amount::Fixed(2)),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(2),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    min: u32::MAX,
                    max: u32::MAX,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Hand,
                    together: vec![],
                },
            ]),
        )
        .with_text("−4: Reveal the top two cards of your library. Put all land cards from among them onto the battlefield and the rest into your hand."),
    )
    .with_ability(
        Ability::loyalty(
            -12,
            vec![],
            // Rule 611.2c: the creatures as it resolves.
            mtg_engine_core::effect::Effect::seq(vec![
                mtg_engine_core::effect::Effect::Pump {
                    what: mtg_engine_core::effect::Objects::Matching(creatures_you_control()),
                    power: mtg_engine_core::effect::Amount::Fixed(5),
                    toughness: mtg_engine_core::effect::Amount::Fixed(5),
                },
                mtg_engine_core::effect::Effect::gain_keyword(
                    mtg_engine_core::effect::Objects::Matching(creatures_you_control()),
                    Trample,
                ),
            ]),
        )
        .with_text("−12: Creatures you control get +5/+5 and gain trample until end of turn."),
    )
}
