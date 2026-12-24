use crate::helpers::*;
use crate::ids::GLISSA_SUNSLAYER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glissa Sunslayer: First strike, deathtouch
// Whenever Glissa Sunslayer deals combat damage to a player, choose one —
// • You draw a card and lose 1 life.
// • Destroy target enchantment.
// • Remove up to three counters from target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLISSA_SUNSLAYER,
        "Glissa Sunslayer",
        "{1}{B}{G}",
        &["Phyrexian", "Zombie", "Elf"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_deals_combat_damage_to_player(),
            None,
            vec![
                (
                    vec![],
                    Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(ObjectFilter::permanent())],
                    Effect::remove_up_to_counters(Objects::Target(0), 3),
                ),
            ],
            false,
        )
        .with_text("Whenever Glissa Sunslayer deals combat damage to a player, choose one —\n• You draw a card and lose 1 life.\n• Destroy target enchantment.\n• Remove up to three counters from target permanent."),
    )
}
