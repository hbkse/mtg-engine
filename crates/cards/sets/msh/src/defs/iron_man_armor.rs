use crate::helpers::*;
use crate::ids::IRON_MAN_ARMOR;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iron Man Armor: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +2/+1 and has flying.
// {2}: If this Equipment isn't a creature, it becomes a 0/0 Construct Hero artifact creature with flying and "This creature gets +1/+1 for each artifact you control" until end of turn.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(IRON_MAN_ARMOR, "Iron Man Armor", "{3}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 1))
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
        .with_ability(
            Ability::activated(
                vec![mana("{2}")],
                vec![],
                Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::creature(),
                    })),
                    // Rule 205.1b: a "[creature types] artifact creature"
                    // keeps its other types but replaces its creature types.
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![Creature],
                            lose_all_creature_types: true,
                            add_subtypes: strings(&["Construct", "Hero"]),
                            set_base_pt: Some((0, 0)),
                            add_abilities: vec![
                                Ability::Keyword(Flying),
                                Ability::Static(StaticAbility::ModifyPowerToughness {
                                    filter: ObjectFilter::attached_self(),
                                    power: artifacts_you_control(),
                                    toughness: artifacts_you_control(),
                                }),
                            ],
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                ),
            )
            .with_text("{2}: If this Equipment isn't a creature, it becomes a 0/0 Construct Hero artifact creature with flying and \"This creature gets +1/+1 for each artifact you control\" until end of turn."),
        )
}
