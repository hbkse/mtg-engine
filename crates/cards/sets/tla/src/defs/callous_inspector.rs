use crate::helpers::*;
use crate::ids::CALLOUS_INSPECTOR;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Callous Inspector: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature dies, it deals 1 damage to you. Create a Clue token. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALLOUS_INSPECTOR,
        "Callous Inspector",
        "{B}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::seq(vec![
                // Rule 608.2h: it deals the damage as it last existed.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(1),
                },
                create_clue(),
            ]),
        )
        .with_text("When this creature dies, it deals 1 damage to you. Create a Clue token."),
    )
}
