use crate::helpers::*;
use crate::ids::INQUISITOR_EISENHORN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Inquisitor Eisenhorn: You may reveal the first card you draw each turn as you draw it. Whenever you reveal an instant or sorcery card this way, create Cherubael, a legendary 4/4 black Demon creature token with flying.
// Whenever Inquisitor Eisenhorn deals combat damage to a player, investigate that many times. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Rules 121.9 / 607.2h: the optional reveal and its linked trigger;
// whether the card was revealed is asked as the trigger resolves.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INQUISITOR_EISENHORN,
        "Inquisitor Eisenhorn",
        "{2}{U}{B}",
        &["Human", "Inquisitor"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayRevealFirstDrawEachTurn))
    .with_ability(
        Ability::triggered(
            Trigger::revealed_this_way(
                ObjectFilter::card_in_hand().any_type(&[CardType::Instant, CardType::Sorcery]),
            ),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("40k", token_ids::CHERUBAEL)),
                count: Amount::Fixed(1),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Whenever you reveal an instant or sorcery card this way, create Cherubael, a legendary 4/4 black Demon creature token with flying."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            // Rule 701.16a: investigating, not just making Clues ("whenever
            // you investigate" sees each time).
            Effect::investigate_by(PlayerRef::Controller, Amount::EventAmount),
        )
        .with_text("Whenever Inquisitor Eisenhorn deals combat damage to a player, investigate that many times."),
    )
}
