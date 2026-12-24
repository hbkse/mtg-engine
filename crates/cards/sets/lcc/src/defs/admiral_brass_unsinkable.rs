use crate::helpers::*;
use crate::ids::ADMIRAL_BRASS_UNSINKABLE;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Admiral Brass, Unsinkable: When Admiral Brass enters, mill four cards.
// At the beginning of combat on your turn, you may return target Pirate creature card from your graveyard to the battlefield with a finality counter on it. It has base power and toughness 4/4. It gains haste until end of turn. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ADMIRAL_BRASS_UNSINKABLE,
        "Admiral Brass, Unsinkable",
        "{2}{U}{B}{R}",
        &["Human", "Pirate"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(4),
        })
        .with_text("When Admiral Brass enters, mill four cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().subtype("Pirate"),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    // Rule 611.2e: "it has base power and toughness 4/4"
                    // applies as it enters; no duration, so it lasts (611.2a).
                    Effect::EntersWith {
                        what: Objects::Target(0),
                        changes: CharacteristicChanges {
                            set_base_pt: Some((4, 4)),
                            ..Default::default()
                        },
                    },
                    Effect::put_onto_battlefield(Objects::Target(0))
                        .with_entry_counters(CounterKind::finality(), Amount::Fixed(1))
                        .named("returned"),
                    Effect::gain_keyword(Objects::named("returned"), Haste),
                ])),
            },
        )
        .with_text("At the beginning of combat on your turn, you may return target Pirate creature card from your graveyard to the battlefield with a finality counter on it. It has base power and toughness 4/4. It gains haste until end of turn."),
    )
}
