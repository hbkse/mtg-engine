use crate::helpers::*;
use crate::ids::TALON_GATES_OF_MADARA;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Talon Gates of Madara: When this land enters, up to one target creature phases out.
// {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
// {4}: Put this card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::land(TALON_GATES_OF_MADARA, "Talon Gates of Madara")
        .with_subtypes(&["Gate"])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().up_to(Amount::Fixed(1))],
                Effect::phase_out(Objects::Target(0)),
            )
            .with_text("When this land enters, up to one target creature phases out."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
        .with_ability(
            // Rule 113.6m: the effect moves this card from the hand, so the
            // ability works only there.
            Ability::activated(
                vec![mana("{4}")],
                vec![],
                Effect::put_onto_battlefield(Objects::Matching(ObjectFilter::this_card_in_hand())),
            )
            .with_text("{4}: Put this card from your hand onto the battlefield."),
        )
}
