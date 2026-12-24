use crate::helpers::*;
use crate::ids::RANGER_CLASS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ranger Class: (Gain the next level as a sorcery to add its ability.)
// When this Class enters, create a 2/2 green Wolf creature token.
// {1}{G}: Level 2
// Whenever you attack, put a +1/+1 counter on target attacking creature.
// {3}{G}: Level 3
// You may look at the top card of your library any time.
// You may cast creature spells from the top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::class(RANGER_CLASS, "Ranger Class", "{1}{G}")
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("afr", token_ids::WOLF_2_2_GREEN),
                1,
            ))
            .with_text("When this Class enters, create a 2/2 green Wolf creature token."),
        )
        .class_level(
            2,
            "{1}{G}",
            vec![
                Ability::triggered(
                    Trigger::attack(Who::You, 1),
                    vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                    plus_one_counter_on(mtg_engine_core::effect::Objects::Target(0)),
                )
                .with_text(
                    "Whenever you attack, put a +1/+1 counter on target attacking creature.",
                ),
            ],
        )
        .class_level(
            3,
            "{3}{G}",
            vec![
                Ability::Static(StaticAbility::MayLookAtTopOfLibrary),
                Ability::Static(StaticAbility::MayPlay {
                    exiled_instead_of_graveyard: false,
                    filter: ObjectFilter::card_in_library()
                        .you_control()
                        .with_type(CardType::Creature)
                        .top_of_library(),
                    cast_only: true,
                    free: false,
                    once_per_type: false,
                    condition: None,
                    additional_costs: vec![],
                    life_for_mana_value: false,
                }),
            ],
        )
}
