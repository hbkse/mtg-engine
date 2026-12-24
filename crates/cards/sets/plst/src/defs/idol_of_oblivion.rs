use crate::helpers::{mana, token};
use crate::ids::IDOL_OF_OBLIVION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::ObjectFilter;

// Idol of Oblivion: {T}: Draw a card. Activate only if you created a token this turn.
// {8}, {T}, Sacrifice this artifact: Create a 10/10 colorless Eldrazi creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IDOL_OF_OBLIVION, "Idol of Oblivion", "{2}")
        .with_ability(
            Ability::Activated(ActivatedAbility {
                // Rule 111.2: a token's owner is the player who created it.
                condition: Some(Condition::Happened {
                    event: EventFilter::new(EventKind::Entered)
                        .object(ObjectFilter::permanent().you_own().token(true)),
                    window: Window::ThisTurn,
                }),
                ..ActivatedAbility::new(vec![Cost::Tap], vec![], Effect::draw(1))
            })
            .with_text("{T}: Draw a card. Activate only if you created a token this turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{8}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens(token("c19", token_ids::ELDRAZI_10_10_COLORLESS), 1),
            )
            .with_text("{8}, {T}, Sacrifice this artifact: Create a 10/10 colorless Eldrazi creature token."),
        )
}
