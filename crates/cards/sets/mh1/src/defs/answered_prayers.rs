use crate::helpers::*;
use crate::ids::ANSWERED_PRAYERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Answered Prayers: Whenever a creature you control enters, you gain 1 life. If this enchantment isn't a creature, it becomes a 3/3 Angel creature with flying in addition to its other types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANSWERED_PRAYERS, "Answered Prayers", "{1}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control()),
            vec![],
            Effect::seq(vec![
                Effect::gain_life(1),
                Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::creature(),
                    })),
                    Effect::until_end_of_turn(
                        Objects::This,
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: strings(&["Angel"]),
                            set_base_pt: Some((3, 3)),
                            add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                            ..Default::default()
                        }),
                    ),
                ),
            ]),
        )
        .with_text("Whenever a creature you control enters, you gain 1 life. If this enchantment isn't a creature, it becomes a 3/3 Angel creature with flying in addition to its other types until end of turn."),
    )
}
