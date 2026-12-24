use crate::helpers::*;
use crate::ids::DRAGON_CURSED_HALLS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Dragon-Cursed Halls: {T}: Add {C}.
// {1}, {T}: Until end of turn, target creature gains "Whenever this creature deals combat damage to a player, create a Treasure token."
pub fn card() -> CardDefinition {
    CardDefinition::land(DRAGON_CURSED_HALLS, "Dragon-Cursed Halls")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::triggered(
                        Trigger::this_deals_combat_damage_to_player(),
                        vec![],
                        Effect::create_tokens(token("hob", token_ids::TREASURE), 1),
                    )
                    .with_text("Whenever this creature deals combat damage to a player, create a Treasure token."),
                ),
            )
            .with_text("{1}, {T}: Until end of turn, target creature gains \"Whenever this creature deals combat damage to a player, create a Treasure token.\""),
        )
}
