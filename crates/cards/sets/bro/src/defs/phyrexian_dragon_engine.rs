use crate::ids::{MISHRA_CLAIMED_BY_GIX, MISHRA_LOST_TO_PHYREXIA, PHYREXIAN_DRAGON_ENGINE};
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Phyrexian Dragon Engine: Double strike
// When this creature enters from your graveyard, you may discard your hand. If you do, draw three cards.
// Unearth {3}{R}{R}
// (Melds with Mishra, Claimed by Gix.)
// The meld reminder text is not rules text; the meld pair is card data
// (rule 713.1): Mishra's ability melds them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_DRAGON_ENGINE,
        "Phyrexian Dragon Engine",
        "{3}",
        &["Phyrexian", "Dragon"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .melds_with(MISHRA_CLAIMED_BY_GIX, MISHRA_LOST_TO_PHYREXIA)
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        // Rule 603.6a: "enters from your graveyard" (a card is only ever in
        // its owner's graveyard, so it's one its controller owns).
        Ability::triggered(
            Trigger::On(
                EventFilter::enters(ObjectFilter::attached_self().you_own())
                    .from(FilterZone::Graveyard),
            ),
            vec![],
            // A hand can be discarded even when it's empty (rule 701.9b).
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::draw(3),
                ])),
            },
        )
        .with_text("When this creature enters from your graveyard, you may discard your hand. If you do, draw three cards."),
    )
    .with_ability(Ability::unearth("{3}{R}{R}"))
}
