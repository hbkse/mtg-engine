use crate::ids::GARZA_ZOL_PLAGUE_QUEEN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate, SourceRelation};

// Garza Zol, Plague Queen: Flying, haste
// Whenever a creature dealt damage by Garza Zol this turn dies, put a +1/+1 counter on Garza Zol.
// Whenever Garza Zol deals combat damage to a player, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARZA_ZOL_PLAGUE_QUEEN,
        "Garza Zol, Plague Queen",
        "{4}{U}{B}{R}",
        &["Vampire", "Noble"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::creature().with(Predicate::Source(SourceRelation::DamagedByIt)),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever a creature dealt damage by Garza Zol this turn dies, put a +1/+1 counter on Garza Zol."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever Garza Zol deals combat damage to a player, you may draw a card."),
    )
}
