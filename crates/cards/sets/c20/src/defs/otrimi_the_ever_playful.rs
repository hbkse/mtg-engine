use crate::helpers::*;
use crate::ids::OTRIMI_THE_EVER_PLAYFUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Otrimi, the Ever-Playful: Mutate {1}{B}{G}{U} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Trample
// Whenever this creature deals combat damage to a player, return target creature card with mutate from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OTRIMI_THE_EVER_PLAYFUL,
        "Otrimi, the Ever-Playful",
        "{3}{B}{G}{U}",
        &["Nightmare", "Beast"],
        6,
        6,
    )
    .legendary()
    .mutate("{1}{B}{G}{U}")
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard()
                    .with_keyword_ability(KeywordAbility::Mutate, true),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever this creature deals combat damage to a player, return target creature card with mutate from your graveyard to your hand."),
    )
}
