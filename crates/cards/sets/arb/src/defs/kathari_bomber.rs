use crate::helpers::*;
use crate::ids::KATHARI_BOMBER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kathari Bomber: Flying
// When this creature deals combat damage to a player, create two 1/1 red Goblin creature tokens and sacrifice this creature.
// Unearth {3}{B}{R} ({3}{B}{R}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(KATHARI_BOMBER, "Kathari Bomber", "{1}{B}{R}", &["Bird", "Shaman"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("arb", token_ids::GOBLIN_1_1_RED), 2),
                    Effect::sacrifice(Objects::This),
                ]),
            )
            .with_text("When this creature deals combat damage to a player, create two 1/1 red Goblin creature tokens and sacrifice this creature."),
        )
        .with_ability(Ability::unearth("{3}{B}{R}"))
}
