use crate::helpers::*;
use crate::ids::SQUEE_DUBIOUS_MONARCH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Squee, Dubious Monarch: Haste
// Whenever Squee attacks, create a 1/1 red Goblin creature token that's tapped and attacking.
// You may cast this card from your graveyard by paying {3}{R} and exiling four other cards from your graveyard rather than paying its mana cost.
pub fn card() -> CardDefinition {
    let exile_other = || Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own().other());
    CardDefinition::creature(
        SQUEE_DUBIOUS_MONARCH,
        "Squee, Dubious Monarch",
        "{2}{R}",
        &["Goblin", "Noble"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("dmu", token_ids::GOBLIN_1_1_RED)),
                count: 1.into(),
                tapped: true,
                counters: vec![],
                attached_to: None,
            }.named("created"),
            // Rule 508.4: it enters attacking.
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ]))
        .with_text("Whenever Squee attacks, create a 1/1 red Goblin creature token that's tapped and attacking."),
    )
    // Rules 601.3 / 118.9: an alternative cost usable only as it's cast
    // from its owner's graveyard, which the card's own permission allows.
    .with_ability(Ability::AlternativeCost {
        cost: cost("{3}{R}"),
        condition: Some(Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::card_in_graveyard().you_own(),
        }),
        additional: vec![exile_other(), exile_other(), exile_other(), exile_other()],
        spend_only_mana_from: None,
    })
    .with_ability(Ability::CastFromGraveyardUsing(AlternativeCost::Printed))
}
