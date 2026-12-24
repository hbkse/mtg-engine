use crate::ids::HEDONISTS_TROVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Hedonist's Trove: When this enchantment enters, exile target opponent's graveyard.
// You may play lands from among cards exiled with this enchantment.
// You may cast spells from among cards exiled with this enchantment. You can't cast more than one spell this way each turn.
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::enchantment(HEDONISTS_TROVE, "Hedonist's Trove", "{5}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::with_filter(TargetFilter::Player(
                    ControllerFilter::Opponent,
                ))],
                // Rule 607.2a: exiled with this enchantment.
                Effect::ExileWithSource(Objects::Matching(
                    ObjectFilter::card_in_graveyard().controlled_by_target(0),
                )),
            )
            .with_text("When this enchantment enters, exile target opponent's graveyard."),
        )
        .with_ability(Ability::Static(StaticAbility::may_play(
            exiled().with_type(CardType::Land),
        )))
        // Rule 601.3: "You can't cast more than one spell this way each
        // turn": no spell cast this turn was a card exiled with it.
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            filter: exiled(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: Some(Condition::Not(Box::new(Condition::Happened {
                event: EventFilter::cast(Who::You, ObjectFilter::spell())
                    .with(EventPredicate::PlayedExiledWithSource),
                window: Window::ThisTurn,
            }))),
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        }))
}
