use crate::ids::KILL_SUIT_CULTIST;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kill-Suit Cultist: This creature attacks each combat if able.
// {B}, Sacrifice this creature: The next time damage would be dealt to target creature this turn, destroy that creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KILL_SUIT_CULTIST,
        "Kill-Suit Cultist",
        "{R}",
        &["Goblin", "Berserker"],
        1,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    // Rule 614.1a: a replacement, not prevention: the damage isn't dealt
    // (ruling).
    .with_ability(
        Ability::activated(
            vec![
                Cost::Mana(ManaCost::parse("{B}").unwrap()),
                Cost::SacrificeThis,
            ],
            vec![TargetSpec::object(ObjectFilter::creature())],
            DamageShield::to(DamageTo::Target(0))
                .next_time()
                .replaced_by(Effect::Destroy(Objects::Target(0)))
                .effect(),
        )
        .with_text("{B}, Sacrifice this creature: The next time damage would be dealt to target creature this turn, destroy that creature instead."),
    )
}
