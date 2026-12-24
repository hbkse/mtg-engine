use crate::helpers::*;
use crate::ids::QUEST_FOR_THE_NECROPOLIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Quest for the Necropolis: Landfall — Whenever a land you control enters, put a quest counter on this enchantment.
// {5}{B}, Sacrifice this enchantment: Put target creature card from a graveyard onto the battlefield under your control. This ability costs {1} less to activate for each quest counter on this enchantment. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(QUEST_FOR_THE_NECROPOLIS, "Quest for the Necropolis", "{B}")
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![],
                put_counters(Objects::This, named("quest"), 1),
            )
            .with_text("Landfall — Whenever a land you control enters, put a quest counter on this enchantment."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                costs_less: Some(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("quest")),
                }),
                ..ActivatedAbility::new(
                    vec![mana("{5}{B}"), Cost::SacrificeThis],
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    )],
                    Effect::put_onto_battlefield(Objects::Target(0)),
                )
            })
            .with_text("{5}{B}, Sacrifice this enchantment: Put target creature card from a graveyard onto the battlefield under your control. This ability costs {1} less to activate for each quest counter on this enchantment. Activate only as a sorcery."),
        )
}
