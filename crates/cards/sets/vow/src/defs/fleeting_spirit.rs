use crate::helpers::*;
use crate::ids::FLEETING_SPIRIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fleeting Spirit: {W}, Exile three cards from your graveyard: This creature gains first strike until end of turn.
// Discard a card: Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let from_graveyard = || Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own());
    CardDefinition::creature(FLEETING_SPIRIT, "Fleeting Spirit", "{1}{W}", &["Spirit"], 3, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{W}"), from_graveyard(), from_graveyard(), from_graveyard()],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
            )
            .with_text("{W}, Exile three cards from your graveyard: This creature gains first strike until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::DiscardCard],
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    }),
                ]),
            )
            .with_text("Discard a card: Exile this creature. Return it to the battlefield under its owner's control at the beginning of the next end step."),
        )
}
