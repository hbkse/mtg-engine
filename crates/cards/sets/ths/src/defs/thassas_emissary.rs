use crate::ids::THASSAS_EMISSARY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thassa's Emissary: Bestow {5}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant creature. It becomes a creature again if it's not attached.)
// Whenever this creature or enchanted creature deals combat damage to a player, draw a card.
// Enchanted creature gets +3/+3.
pub fn card() -> CardDefinition {
    CardDefinition::creature(THASSAS_EMISSARY, "Thassa's Emissary", "{3}{U}", &["Crab"], 3, 3)
        .also_type(CardType::Enchantment)
        .bestow("{5}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_deals_combat_damage_to_player(),
                    Trigger::deals_damage(
                        ObjectFilter::attached(),
                        Some(true),
                        DamageRecipient::Player(Who::Any),
                    ),
                ]),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever this creature or enchanted creature deals combat damage to a player, draw a card."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 3))
}
