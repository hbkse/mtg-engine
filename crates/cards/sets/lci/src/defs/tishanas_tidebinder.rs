use crate::ids::TISHANAS_TIDEBINDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tishana's Tidebinder: Flash
// When this creature enters, counter up to one target activated or triggered ability. If an ability of an artifact, creature, or planeswalker is countered this way, that permanent loses all abilities for as long as this creature remains on the battlefield. (Mana abilities can't be targeted.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TISHANAS_TIDEBINDER,
        "Tishana's Tidebinder",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::stack_ability().optional()],
            Effect::seq(vec![
                Effect::counter(0),
                // Rules 701.6a / 113.7a: the countered ability's source,
                // still on the battlefield, if it's an artifact, creature or
                // planeswalker.
                Effect::call("remembered", Objects::CounteredAbilitySources),
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::SourceRemainsOnBattlefield,
                    effect: Box::new(Effect::Continuous {
                        what: Objects::Matching(
                            ObjectFilter::permanent()
                                .any_type(&[
                                    CardType::Artifact,
                                    CardType::Creature,
                                    CardType::Planeswalker,
                                ])
                                .among(Objects::named("remembered")),
                        ),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            lose_all_abilities: true,
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    }),
                },
            ]),
        )
        .with_text("When this creature enters, counter up to one target activated or triggered ability. If an ability of an artifact, creature, or planeswalker is countered this way, that permanent loses all abilities for as long as this creature remains on the battlefield."),
    )
}
