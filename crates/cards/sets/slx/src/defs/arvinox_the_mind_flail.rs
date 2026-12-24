use crate::helpers::*;
use crate::ids::ARVINOX_THE_MIND_FLAIL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Arvinox, the Mind Flail: Arvinox isn't a creature unless you control three or more permanents you don't own.
// At the beginning of your end step, exile the bottom card of each opponent's library face down. For as long as those cards remain exiled, you may look at them, you may cast permanent spells from among them, and you may spend mana as though it were mana of any color to cast those spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARVINOX_THE_MIND_FLAIL, "Arvinox, the Mind Flail", "{4}{B}{B}{B}", &["Horror"], 9, 9)
        .legendary()
        .also_type(CardType::Enchantment)
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(control_at_least(
                ObjectFilter::permanent().owned_by(ControllerFilter::Opponent),
                3,
            ))),
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    lose_types: vec![CardType::Creature],
                    ..CharacteristicChanges::default()
                },
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![
                    Effect::ExileFaceDown(Objects::BottomOfLibrary {
                        of: PlayerRef::EachOpponent,
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    Effect::MayLookWhileExiled {
                        what: Objects::named("exiled"),
                        player: PlayerRef::Controller,
                    },
                    // Rule 609.4b: any color, so not for {C} costs.
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::WhileExiled,
                        free: false,
                        cast_only: true,
                        terms: PlayTerms {
                            any_color: true,
                            spells: Some(ObjectFilter::spell().any_type(&CardType::PERMANENT_TYPES)),
                            ..Default::default()
                        },
                    },
                ]),
            )
            .with_text("At the beginning of your end step, exile the bottom card of each opponent's library face down. For as long as those cards remain exiled, you may look at them, you may cast permanent spells from among them, and you may spend mana as though it were mana of any color to cast those spells."),
        )
}
