use crate::helpers::*;
use crate::ids::HOLLOW_SPECTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hollow Specter: Flying
// Whenever this creature deals combat damage to a player, you may pay {X}. If you do, that player reveals X cards from their hand and you choose one of them. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLLOW_SPECTER,
        "Hollow Specter",
        "{1}{B}{B}",
        &["Specter"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            may_pay_x(reveals_and_discards(
                PlayerRef::Triggering,
                ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer),
                Amount::X,
            )),
        )
        .with_text("Whenever this creature deals combat damage to a player, you may pay {X}. If you do, that player reveals X cards from their hand and you choose one of them. That player discards that card."),
    )
}
