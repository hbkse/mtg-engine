use crate::ids::Q_YOUR_ILLUSTRIOUS_HOST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Q, Your Illustrious Host: Tap three untapped Faeries you control: Exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost.
pub fn card() -> CardDefinition {
    let nonland_in_exile = || ObjectFilter::card_in_exile().not_type(CardType::Land);
    CardDefinition::creature(
        Q_YOUR_ILLUSTRIOUS_HOST,
        "Q, Your Illustrious Host",
        "{W}{U}{B}{R}{G}",
        &["Q"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::permanent()
                    .subtype("Faerie")
                    .you_control()
                    .tapped(false),
                3,
            )],
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(nonland_in_exile()),
                    with_source: false,
                }
                .named("exiled"),
                // "That card": the nonland card among those exiled.
                Effect::may_cast(
                    Objects::Matching(nonland_in_exile().among(Objects::named("exiled"))),
                    true,
                ),
            ]),
        )
        .with_text("Tap three untapped Faeries you control: Exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost."),
    )
}
