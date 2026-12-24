use crate::helpers::*;
use crate::ids::ONE_WITH_NATURE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// One with Nature: Enchant creature
// Whenever enchanted creature deals combat damage to a player, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ONE_WITH_NATURE,
        "One with Nature",
        "{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            may(search_basic_lands(1, CardDestination::BattlefieldTapped)),
        )
        .with_text("Whenever enchanted creature deals combat damage to a player, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."),
    )
}
