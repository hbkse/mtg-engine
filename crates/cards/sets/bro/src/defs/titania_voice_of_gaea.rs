use crate::helpers::*;
use crate::ids::{ARGOTH_SANCTUM_OF_NATURE, TITANIA_GAEA_INCARNATE, TITANIA_VOICE_OF_GAEA};
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Titania, Voice of Gaea: Reach
// Whenever one or more land cards are put into your graveyard from anywhere, you gain 2 life.
// At the beginning of your upkeep, if there are four or more land cards in your graveyard and you both own and control Titania, Voice of Gaea and a land named Argoth, Sanctum of Nature, exile them, then meld them into Titania, Gaea Incarnate.
pub fn card() -> CardDefinition {
    let argoth = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .named("Argoth, Sanctum of Nature")
    };
    CardDefinition::creature(
        TITANIA_VOICE_OF_GAEA,
        "Titania, Voice of Gaea",
        "{1}{G}{G}",
        &["Elemental"],
        3,
        4,
    )
    .legendary()
    .melds_with(ARGOTH_SANCTUM_OF_NATURE, TITANIA_GAEA_INCARNATE)
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Any)
                    .to(FilterZone::Graveyard)
                    .object(
                        ObjectFilter::in_zone(FilterZone::Graveyard)
                            .with_type(CardType::Land)
                            .you_own()
                            .token(false),
                    ),
            ),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("Whenever one or more land cards are put into your graveyard from anywhere, you gain 2 life."),
    )
    .with_ability(
        // Rules 603.4 / 713.1a: an intervening "if", checked again as it
        // resolves.
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::All(vec![
                Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Land)
                            .you_own(),
                    ),
                    n: 4,
                },
                you_own_and_control_this_and(argoth()),
            ]),
            vec![],
            Effect::meld_with(argoth().you_own().you_control()),
        )
        .with_text("At the beginning of your upkeep, if there are four or more land cards in your graveyard and you both own and control Titania, Voice of Gaea and a land named Argoth, Sanctum of Nature, exile them, then meld them into Titania, Gaea Incarnate."),
    )
}
