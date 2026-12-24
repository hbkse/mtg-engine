use crate::helpers::*;
use crate::ids::ZACAMA_PRIMAL_CALAMITY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Zacama, Primal Calamity: Reach, vigilance, trample
// When Zacama enters, if you cast it, untap all lands you control.
// {2}{R}: Zacama deals 3 damage to target creature.
// {2}{G}: Destroy target artifact or enchantment.
// {2}{W}: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZACAMA_PRIMAL_CALAMITY,
        "Zacama, Primal Calamity",
        "{6}{R}{G}{W}",
        &["Elder", "Dinosaur"],
        9,
        9,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::Vigilance, Keyword::Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            Effect::Untap(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(mtg_engine_core::card::CardType::Land)
                    .you_control(),
            )),
        )
        .with_text("When Zacama enters, if you cast it, untap all lands you control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}")],
            vec![TargetSpec::creature()],
            Effect::damage(3, 0),
        )
        .with_text("{2}{R}: Zacama deals 3 damage to target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{2}{G}: Destroy target artifact or enchantment."),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{W}")], vec![], Effect::gain_life(3))
            .with_text("{2}{W}: You gain 3 life."),
    )
}
