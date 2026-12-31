use crate::helpers::*;
use crate::ids::BASRI_TOMORROWS_CHAMPION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Basri, Tomorrow's Champion: {W}, {T}, Exert Basri: Create a 1/1 white Cat creature token with lifelink. (An exerted creature won't untap during your next untap step.)
// Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)
// When you cycle this card, Cats you control gain hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    let cats = || Objects::Matching(ObjectFilter::permanent().subtype("Cat").you_control());
    CardDefinition::creature(
        BASRI_TOMORROWS_CHAMPION,
        "Basri, Tomorrow's Champion",
        "{W}",
        &["Human", "Knight"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        // Rule 701.43a: exerting is part of the cost.
        Ability::activated(
            vec![Cost::Mana(cost("{W}")), Cost::Tap, Cost::ExertThis],
            vec![],
            Effect::create_tokens(token("dft", token_ids::CAT_1_1_WHITE_LIFELINK), 1),
        )
        .with_text("{W}, {T}, Exert Basri: Create a 1/1 white Cat creature token with lifelink."),
    )
    .with_ability(Ability::cycling("{2}{W}"))
    .with_ability(
        Ability::triggered(
            Trigger::CycleThis,
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(cats(), Keyword::Hexproof),
                Effect::gain_keyword(cats(), Keyword::Indestructible),
            ]),
        )
        .with_text("When you cycle this card, Cats you control gain hexproof and indestructible until end of turn."),
    )
}
