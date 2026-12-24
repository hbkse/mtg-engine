use crate::helpers::*;
use crate::ids::AUTHOR_OF_SHADOWS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Author of Shadows: When this creature enters, exile all opponents' graveyards. Choose a nonland card exiled this way. You may cast that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AUTHOR_OF_SHADOWS, "Author of Shadows", "{4}{B}", &["Shade", "Warlock"], 3, 3)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
                ))
                .named("exiled"),
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_exile()
                        .not_type(CardType::Land)
                        .among(Objects::named("exiled")),
                    1,
                )
                .named("chosen"),
                Effect::MayPlay {
                    what: Objects::named("chosen"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: true,
                    terms: PlayTerms {
                        any_color: true,
                        ..Default::default()
                    },
                },
            ]))
            .with_text("When this creature enters, exile all opponents' graveyards. Choose a nonland card exiled this way. You may cast that card for as long as it remains exiled, and you may spend mana as though it were mana of any color to cast that spell."),
        )
}
