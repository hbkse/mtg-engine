use crate::helpers::*;
use crate::ids::LIGHTNING_REAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lightning Reaver: Haste; fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// Whenever this creature deals combat damage to a player, put a charge counter on it.
// At the beginning of your end step, this creature deals damage equal to the number of charge counters on it to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIGHTNING_REAVER, "Lightning Reaver", "{3}{B}{R}", &["Zombie", "Beast"], 3, 3)
        .with_keywords(&[Keyword::Haste, Keyword::Fear])
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::attached_self(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("Whenever this creature deals combat damage to a player, put a charge counter on it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("charge")),
                    },
                },
            )
            .with_text("At the beginning of your end step, this creature deals damage equal to the number of charge counters on it to each opponent."),
        )
}
