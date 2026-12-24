use crate::helpers::*;
use crate::ids::KEEPER_OF_THE_FLAME;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Keeper of the Flame: {R}, {T}: Choose target opponent who has more life than you do as you activate this ability. This creature deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPER_OF_THE_FLAME,
        "Keeper of the Flame",
        "{R}{R}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap],
            vec![TargetSpec::opponent_who_as_chosen(
                Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                        Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    ),
                    n: 1,
                },
            )],
            Effect::damage(2, 0),
        )
        .with_text("{R}, {T}: Choose target opponent who has more life than you do as you activate this ability. This creature deals 2 damage to that player."),
    )
}
