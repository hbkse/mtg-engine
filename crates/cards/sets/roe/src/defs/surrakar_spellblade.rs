use crate::helpers::*;
use crate::ids::SURRAKAR_SPELLBLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Surrakar Spellblade: Whenever you cast an instant or sorcery spell, you may put a charge counter on this creature.
// Whenever this creature deals combat damage to a player, you may draw X cards, where X is the number of charge counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURRAKAR_SPELLBLADE,
        "Surrakar Spellblade",
        "{1}{U}{U}",
        &["Surrakar"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery])),
            vec![],
            Effect::Optional {
                effect: Box::new(put_counters(Objects::This, named("charge"), 1)),
            },
        )
        .with_text("Whenever you cast an instant or sorcery spell, you may put a charge counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("charge")),
                    },
                }),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may draw X cards, where X is the number of charge counters on it."),
    )
}
