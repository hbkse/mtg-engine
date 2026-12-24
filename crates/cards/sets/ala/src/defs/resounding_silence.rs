use crate::ids::RESOUNDING_SILENCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Resounding Silence: Exile target attacking creature.
// Cycling {5}{G}{W}{U} ({5}{G}{W}{U}, Discard this card: Draw a card.)
// When you cycle this card, exile up to two target attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESOUNDING_SILENCE, "Resounding Silence", "{3}{W}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::exile(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{5}{G}{W}{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![
                    TargetSpec::object(ObjectFilter::creature().attacking())
                        .up_to(Amount::Fixed(2)),
                ],
                Effect::exile(Objects::EachTarget),
            )
            .with_text("When you cycle this card, exile up to two target attacking creatures."),
        )
}
