use crate::helpers::*;
use crate::ids::KARN_SCION_OF_URZA;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Karn, Scion of Urza: +1: Reveal the top two cards of your library. An opponent chooses one of them. Put that card into your hand and exile the other with a silver counter on it.
// −1: Put a card you own with a silver counter on it from exile into your hand.
// −2: Create a 0/0 colorless Construct artifact creature token with "This token gets +1/+1 for each artifact you control."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(KARN_SCION_OF_URZA, "Karn, Scion of Urza", "{4}", "Karn", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::Reveal(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(mtg_engine_core::effect::Amount::Fixed(2)),
                    }),
                    // The two revealed cards, marked as the last group.
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::TopOfLibrary(2),
                        filter: ObjectFilter::card_in_library(),
                        min: u32::MAX,
                        max: 2,
                        destination: CardDestination::Stay,
                        rest: RestDestination::Stay,
                        together: vec![],
                    }.named("taken"),
                    Effect::choose_objects(
                        PlayerRef::EachOpponent,
                        ObjectFilter::card_in_library().among(Objects::named("taken")),
                        1,
                    ).named("chosen"),
                    // The other one first (the chosen card is still among
                    // the revealed pair), then the chosen card to hand.
                    Effect::exile(Objects::Matching(
                        ObjectFilter::card_in_library()
                            .among(Objects::named("taken"))
                            .other_than(Objects::named("chosen")),
                    )).named("exiled"),
                    put_counters(Objects::named("exiled"), named("silver"), 1),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("+1: Reveal the top two cards of your library. An opponent chooses one of them. Put that card into your hand and exile the other with a silver counter on it."),
        )
        .with_ability(
            Ability::loyalty(
                -1,
                vec![],
                Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile()
                            .you_own()
                            .with_counter(named("silver")),
                        1,
                    ).named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("−1: Put a card you own with a silver counter on it from exile into your hand."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                Effect::create_tokens(token("dom", token_ids::CONSTRUCT_0_0_COLORLESS), 1),
            )
            .with_text("−2: Create a 0/0 colorless Construct artifact creature token with \"This token gets +1/+1 for each artifact you control.\""),
        )
}
