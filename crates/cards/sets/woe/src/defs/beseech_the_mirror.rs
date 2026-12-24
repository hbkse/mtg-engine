use crate::ids::BESEECH_THE_MIRROR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Beseech the Mirror: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// Search your library for a card, exile it face down, then shuffle. If this spell was bargained, you may cast the exiled card without paying its mana cost if that spell's mana value is 4 or less. Put the exiled card into your hand if it wasn't cast this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BESEECH_THE_MIRROR, "Beseech the Mirror", "{1}{B}{B}{B}")
        .with_ability(Ability::bargain())
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library(),
                    1,
                    CardDestination::ExileFaceDown,
                )
                .named("found"),
                // "If that spell's mana value is 4 or less": the spell as
                // proposed (601.2b-c), an Adventure by its inset spell
                // (716.3), not the face-down card in exile (406.3a).
                Effect::when(
                    Condition::bargained(),
                    Effect::CastIfAble {
                        less: 0,
                        what: Objects::named("found"),
                        player: PlayerRef::Controller,
                        free: true,
                        optional: true,
                        exiled_instead_of_graveyard: false,
                        cost: None,
                        any_mana: false,
                        transformed: false,
                        face_down: false,
                        spell_max_mana_value: Some(Amount::Fixed(4)),
                        spells: None,
                    },
                ),
                // Rule 400.7: a card that was cast is a new object, so only
                // a card still exiled is put into the hand.
                Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::card_in_exile().among(Objects::named("found")),
                )),
            ]),
        )
}
