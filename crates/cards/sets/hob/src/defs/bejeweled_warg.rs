use crate::helpers::*;
use crate::ids::BEJEWELED_WARG;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Bejeweled Warg: Trample
// Whenever this creature deals combat damage to a player, choose one —
// • Put a +1/+1 counter on target Wolf you control.
// • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(BEJEWELED_WARG, "Bejeweled Warg", "{1}{G}", &["Wolf"], 3, 2)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered_modal(
                Trigger::this_deals_combat_damage_to_player(),
                None,
                vec![
                    (
                        vec![TargetSpec::object(ObjectFilter::permanent().you_control().subtype("Wolf"))],
                        plus_one_counter(Objects::Target(0)),
                    ),
                    (
                        vec![],
                        Effect::create_tokens(token("hob", token_ids::TREASURE), 1),
                    ),
                ],
                false,
            )
            .with_text("Whenever this creature deals combat damage to a player, choose one —\n• Put a +1/+1 counter on target Wolf you control.\n• Create a Treasure token."),
        )
}
