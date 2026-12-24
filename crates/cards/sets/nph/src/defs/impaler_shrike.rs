use crate::ids::IMPALER_SHRIKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Impaler Shrike: Flying
// Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IMPALER_SHRIKE,
        "Impaler Shrike",
        "{2}{U}{U}",
        &["Phyrexian", "Bird"],
        3,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(Effect::draw(3))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, draw three cards."),
    )
}
