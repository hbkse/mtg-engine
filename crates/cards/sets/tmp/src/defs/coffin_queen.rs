use crate::helpers::*;
use crate::ids::COFFIN_QUEEN;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Coffin Queen: You may choose not to untap this creature during your untap step.
// {2}{B}, {T}: Put target creature card from a graveyard onto the battlefield under your control. When this creature becomes untapped or you lose control of this creature, exile that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COFFIN_QUEEN,
        "Coffin Queen",
        "{2}{B}",
        &["Zombie", "Wizard"],
        1,
        1,
    )
    // Rule 502.3.
    .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            )],
            Effect::seq(vec![
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }
                .named("creature"),
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::AnyOf(vec![
                        Trigger::becomes_untapped(ObjectFilter::attached_self()),
                        Trigger::On(
                            EventFilter::gains_control(Who::Any, Who::You)
                                .object(ObjectFilter::attached_self()),
                        ),
                        Trigger::this_leaves(),
                    ]))),
                    Effect::exile(Objects::named("creature")),
                ),
            ]),
        )
        .with_text("{2}{B}, {T}: Put target creature card from a graveyard onto the battlefield under your control. When this creature becomes untapped or you lose control of this creature, exile that creature."),
    )
}
