use crate::helpers::*;
use crate::ids::SOLSTICE_REVELATIONS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Solstice Revelations: Exile cards from the top of your library until you exile a nonland card. You may cast that card without paying its mana cost if the spell's mana value is less than the number of Mountains you control. If you don't cast that card this way, put it into your hand.
// Flashback {6}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    // The nonland card exiled this way (while it's still in exile).
    let that_card = || {
        ObjectFilter::card_in_exile()
            .among(Objects::named("exiled"))
            .not_type(Land)
    };
    let mountains = count(ObjectFilter::permanent().subtype("Mountain").you_control());
    CardDefinition::instant(SOLSTICE_REVELATIONS, "Solstice Revelations", "{2}{R}")
        .with_subtypes(&["Lesson"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ExileFromTopUntil {
                    player: PlayerRef::Controller,
                    until: ExileUntil::Matching(
                        ObjectFilter::in_zone(FilterZone::Any).not_type(Land),
                    ),
                    with_source: false,
                }
                .named("exiled"),
                Effect::CastIfAble {
                    less: 0,
                    any_mana: false,
                    transformed: false,
                    face_down: false,
                    // "The spell's mana value" (601.3, 716.3), not the card's.
                    spell_max_mana_value: Some(Amount::Plus(Box::new(mountains), -1)),
                    spells: None,
                    what: Objects::Matching(that_card()),
                    player: PlayerRef::Controller,
                    free: true,
                    optional: true,
                    exiled_instead_of_graveyard: false,
                    cost: None,
                },
                // Cast, it's on the stack now (a new object, rule 400.7).
                Effect::ReturnToHand(Objects::Matching(that_card())),
            ]),
        )
        .with_ability(Ability::flashback("{6}{R}"))
}
