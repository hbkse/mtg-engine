use crate::ids::NECROTIC_PLAGUE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Necrotic Plague: Enchant creature
// Enchanted creature has "At the beginning of your upkeep, sacrifice this creature."
// When enchanted creature dies, its controller chooses target creature one of their opponents controls. Return this card from its owner's graveyard to the battlefield attached to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NECROTIC_PLAGUE,
        "Necrotic Plague",
        "{2}{B}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text("At the beginning of your upkeep, sacrifice this creature."),
        ),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            // "One of their opponents": not the enchanted creature's
            // controller ("you" would be this Aura's controller, rule
            // 115.1, whoever chooses).
            vec![TargetSpec::object(ObjectFilter::creature().except(
                ObjectFilter::permanent().controlled_by(ControllerFilter::ControllerOfAttached),
            ))],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: Some(Objects::Target(0)),
            },
        )
        .targets_chosen_by(PlayerRef::ControllerOfAttached)
        .with_text("When enchanted creature dies, its controller chooses target creature one of their opponents controls. Return this card from its owner's graveyard to the battlefield attached to that creature."),
    )
}
