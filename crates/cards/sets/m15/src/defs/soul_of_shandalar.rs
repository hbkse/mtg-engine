use crate::helpers::*;
use crate::ids::SOUL_OF_SHANDALAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soul of Shandalar: First strike
// {3}{R}{R}: This creature deals 3 damage to target player or planeswalker and 3 damage to up to one target creature that player or that planeswalker's controller controls.
// {3}{R}{R}, Exile this card from your graveyard: It deals 3 damage to target player or planeswalker and 3 damage to up to one target creature that player or that planeswalker's controller controls.
pub fn card() -> CardDefinition {
    // Rule 115.1: "that player or that planeswalker's controller".
    let targets = || {
        vec![
            TargetSpec::player_or_planeswalker(),
            TargetSpec::object(ObjectFilter::creature().controlled_by_target_or_its_controller(0))
                .optional()
                .separate_word(),
        ]
    };
    // Rule 120.4d: both at once.
    let blast = || Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Several(vec![DamageTo::Target(0), DamageTo::Target(1)]),
        amount: Amount::Fixed(3),
    };
    CardDefinition::creature(SOUL_OF_SHANDALAR, "Soul of Shandalar", "{4}{R}{R}", &["Avatar"], 6, 6)
        .with_keywords(&[Keyword::FirstStrike])
        .with_ability(
            Ability::activated(vec![mana("{3}{R}{R}")], targets(), blast())
                .with_text("{3}{R}{R}: This creature deals 3 damage to target player or planeswalker and 3 damage to up to one target creature that player or that planeswalker's controller controls."),
        )
        .with_ability(
            from_graveyard(vec![mana("{3}{R}{R}"), Cost::ExileThis], targets(), blast(), false)
                .with_text("{3}{R}{R}, Exile this card from your graveyard: It deals 3 damage to target player or planeswalker and 3 damage to up to one target creature that player or that planeswalker's controller controls."),
        )
}
