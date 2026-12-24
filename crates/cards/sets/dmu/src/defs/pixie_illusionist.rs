use crate::helpers::*;
use crate::ids::PIXIE_ILLUSIONIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Pixie Illusionist: Kicker {3}{G} (You may pay an additional {3}{G} as you cast this spell.)
// Flying
// If this creature was kicked, it enters with two +1/+1 counters on it.
// {T}: Target land you control becomes the basic land type of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIXIE_ILLUSIONIST,
        "Pixie Illusionist",
        "{U}",
        &["Faerie", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::kicker("{3}{G}"))
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: Some(Condition::Kicked),
    }))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![land_you_control()],
            Effect::seq(vec![
                Effect::ChooseBasicLandType,
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_chosen_type: true,
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            ]),
        )
        .with_text("{T}: Target land you control becomes the basic land type of your choice until end of turn."),
    )
}
