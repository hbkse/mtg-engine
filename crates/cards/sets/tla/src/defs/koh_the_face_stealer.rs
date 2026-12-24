use crate::ids::KOH_THE_FACE_STEALER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Koh, the Face Stealer: When Koh enters, exile up to one other target creature.
// Whenever another nontoken creature dies, you may exile it.
// Pay 1 life: Choose a creature card exiled with Koh.
// Koh has all activated and triggered abilities of the last chosen card.
pub fn card() -> CardDefinition {
    let exiled_with_koh = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::creature(
        KOH_THE_FACE_STEALER,
        "Koh, the Face Stealer",
        "{4}{B}{B}",
        &["Shapeshifter", "Spirit"],
        6,
        6,
    )
    .legendary()
    // Rule 607.2a: the exiles are linked to the choosing ability ("exiled
    // with Koh").
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().other()).optional()],
            Effect::ExileWithSource(Objects::Target(0)),
        )
        .with_text("When Koh enters, exile up to one other target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().token(false).other()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ExileWithSource(Objects::Triggering)),
            },
        )
        .with_text("Whenever another nontoken creature dies, you may exile it."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(1)],
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    add_to_chosen: false,
                    chooser: PlayerRef::Controller,
                    filter: exiled_with_koh().with_type(Creature),
                    count: mtg_engine_core::effect::Amount::Fixed(1),
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::Remember(Objects::named("chosen")),
            ]),
        )
        .with_text("Pay 1 life: Choose a creature card exiled with Koh."),
    )
    // Rules 613.1f / 607.2: the abilities of the card the linked ability
    // last chose.
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        exiled_with_koh().remembered_by_source(),
        true,
    )))
}
