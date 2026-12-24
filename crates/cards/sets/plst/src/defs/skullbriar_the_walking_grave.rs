use crate::helpers::*;
use crate::ids::SKULLBRIAR_THE_WALKING_GRAVE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::FilterZone;

// Skullbriar, the Walking Grave: Haste
// Whenever Skullbriar deals combat damage to a player, put a +1/+1 counter on it.
// Counters remain on Skullbriar as it moves to any zone other than a player's hand or library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKULLBRIAR_THE_WALKING_GRAVE,
        "Skullbriar, the Walking Grave",
        "{B}{G}",
        &["Zombie", "Elemental"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text(
            "Whenever Skullbriar deals combat damage to a player, put a +1/+1 counter on it.",
        ),
    )
    .with_ability(Ability::Static(StaticAbility::CountersRemain {
        except: vec![FilterZone::Hand, FilterZone::Library],
    }))
}
