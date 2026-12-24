use crate::helpers::*;
use crate::ids::ETHERSWORN_ADJUDICATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ethersworn Adjudicator: Flying
// {1}{W}{B}, {T}: Destroy target creature or enchantment.
// {2}{U}: Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHERSWORN_ADJUDICATOR,
        "Ethersworn Adjudicator",
        "{4}{U}",
        &["Vedalken", "Knight"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Creature)
                    .with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}{W}{B}, {T}: Destroy target creature or enchantment."),
    )
    .with_ability(
        Ability::activated(vec![mana("{2}{U}")], vec![], Effect::Untap(Objects::This))
            .with_text("{2}{U}: Untap this creature."),
    )
}
