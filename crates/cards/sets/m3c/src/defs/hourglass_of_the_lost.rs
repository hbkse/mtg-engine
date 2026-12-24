use crate::helpers::*;
use crate::ids::HOURGLASS_OF_THE_LOST;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;

// Hourglass of the Lost: {T}: Add {W}. Put a time counter on this artifact.
// {T}, Remove X time counters from this artifact and exile it: Return each nonland permanent card with mana value X from your graveyard to the battlefield. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HOURGLASS_OF_THE_LOST, "Hourglass of the Lost", "{2}{W}")
        .with_ability(
            Ability::mana_ability(
                vec![Cost::Tap],
                Effect::seq(vec![
                    Effect::produce(ManaProduce::Fixed(vec![ManaType::White])),
                    put_counters(Objects::This, named("time"), 1),
                ]),
            )
            .with_text("{T}: Add {W}. Put a time counter on this artifact."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                ..ActivatedAbility::new(
                    vec![
                        Cost::Tap,
                        Cost::RemoveXCounters(named("time")),
                        Cost::ExileThis,
                    ],
                    vec![],
                    Effect::put_onto_battlefield(Objects::Matching(
                        nonland_permanent_card_in_your_graveyard().mana_value_amount(Amount::X),
                    )),
                )
            })
            .with_text("{T}, Remove X time counters from this artifact and exile it: Return each nonland permanent card with mana value X from your graveyard to the battlefield. Activate only as a sorcery."),
        )
}
