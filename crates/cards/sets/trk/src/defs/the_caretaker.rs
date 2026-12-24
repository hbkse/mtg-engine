use crate::ids::THE_CARETAKER;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// The Caretaker: Vigilance, ward {2}
// At the beginning of each end step, if you faced a dilemma this turn, target opponent exiles cards from the top of their library until they exile a nonland card. You may cast that card without paying its mana cost. (You face a dilemma as you choose one or more modes for a spell or ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(THE_CARETAKER, "The Caretaker", "{5}{U}", &["Elemental"], 5, 6)
        .legendary()
        .with_keywords(&[Vigilance])
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            // Rules 603.4 / 700.17: an intervening "if".
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::faced_dilemma_this_turn(),
                vec![TargetSpec::opponent()],
                Effect::seq(vec![
                    // Rule 701.13a: exiled one at a time until a nonland
                    // card.
                    Effect::ExileFromTopUntil {
                        player: PlayerRef::Target(0),
                        until: ExileUntil::Matching(
                            ObjectFilter::card_in_exile().not_type(CardType::Land),
                        ),
                        with_source: false,
                    }.named("exiled"),
                    Effect::CastAnyNumber {
                        what: Objects::Matching(
                            ObjectFilter::card_in_exile()
                                .among(Objects::named("exiled"))
                                .not_type(CardType::Land),
                        ),
                        free: true,
                        max: Some(1),
                        play_lands: false,
                        spells: None,
                        max_total_mana_value: None,
                        exiled_instead_of_graveyard: false,
                    },
                ]),
            )
            .with_text("At the beginning of each end step, if you faced a dilemma this turn, target opponent exiles cards from the top of their library until they exile a nonland card. You may cast that card without paying its mana cost."),
        )
}
