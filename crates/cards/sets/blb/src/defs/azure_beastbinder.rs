use crate::ids::AZURE_BEASTBINDER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Azure Beastbinder: Vigilance
// This creature can't be blocked by creatures with power 2 or greater.
// Whenever this creature attacks, up to one target artifact, creature, or planeswalker an opponent controls loses all abilities until your next turn. If it's a creature, it also has base power and toughness 2/2 until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZURE_BEASTBINDER,
        "Azure Beastbinder",
        "{1}{U}",
        &["Rat", "Rogue"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power(2)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .any_type(&[CardType::Artifact, CardType::Creature, CardType::Planeswalker])
                    .opponent_controls(),
            )
            .optional()],
            Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_all_abilities: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature(),
                    },
                    Effect::set_base_power_toughness(
                        Objects::Target(0),
                        mtg_engine_core::effect::Amount::Fixed(2),
                        mtg_engine_core::effect::Amount::Fixed(2),
                        true,
                    ),
                ),
            ]))),
        )
        .with_text("Whenever this creature attacks, up to one target artifact, creature, or planeswalker an opponent controls loses all abilities until your next turn. If it's a creature, it also has base power and toughness 2/2 until your next turn."),
    )
}
