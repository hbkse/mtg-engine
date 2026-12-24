use crate::helpers::*;
use crate::ids::BARRENSTEPPE_SIEGE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Barrensteppe Siege: As this enchantment enters, choose Abzan or Mardu.
// • Abzan — At the beginning of your end step, put a +1/+1 counter on each creature you control.
// • Mardu — At the beginning of your end step, if a creature died under your control this turn, each opponent sacrifices a creature of their choice.
// Rule 614.12c: "[Anchor word] — [ability]" means "as long as
// [anchor word] was chosen, this permanent has [ability]".
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BARRENSTEPPE_SIEGE, "Barrensteppe Siege", "{2}{W}{B}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::AnchorWord))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(0),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered(
                        Trigger::your_end_step(),
                        vec![],
                        Effect::PutCounters {
                            on: mtg_engine_core::effect::Objects::Matching(creatures_you_control()),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(1),
                        },
                    )
                    .with_text("At the beginning of your end step, put a +1/+1 counter on each creature you control."),
                ),
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::AnchorWordChosen(1),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(
                    Ability::triggered_if(
                        Trigger::your_end_step(),
                        // "Under your control": the creature as it died.
                        Condition::happened_this_turn(EventFilter::dies(creatures_you_control())),
                        vec![],
                        Effect::PlayerSacrifices {
                            // Rule 101.4: each player chooses in turn order, then all of them
                            // are sacrificed at once.
                            player: PlayerRef::EachOpponent,
                            filter: ObjectFilter::creature(),
                            count: Amount::Fixed(1),
                        },
                    )
                    .with_text("At the beginning of your end step, if a creature died under your control this turn, each opponent sacrifices a creature of their choice."),
                ),
            },
        ))
}
