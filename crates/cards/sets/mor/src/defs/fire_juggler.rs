use crate::ids::FIRE_JUGGLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fire Juggler: Whenever this creature becomes blocked, clash with an opponent. If you win, this creature deals 4 damage to each creature blocking it. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIRE_JUGGLER,
        "Fire Juggler",
        "{2}{R}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::seq(vec![
                Effect::clash(),
                Effect::when(
                    Condition::won_clash(),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(
                            ObjectFilter::creature().blocking(ObjectFilter::attached_self()),
                        ),
                        amount: Amount::Fixed(4),
                    },
                ),
            ]),
        )
        .with_text("Whenever this creature becomes blocked, clash with an opponent. If you win, this creature deals 4 damage to each creature blocking it."),
    )
}
