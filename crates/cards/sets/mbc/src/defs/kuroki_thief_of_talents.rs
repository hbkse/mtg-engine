use crate::helpers::*;
use crate::ids::KUROKI_THIEF_OF_TALENTS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Kuroki, Thief of Talents: Menace
// At the beginning of your end step, target opponent may draw four cards. If they do, look at that player's hand and you may cast a spell from their hand without paying its mana cost. If they don't, put two +1/+1 counters on Kuroki.
pub fn card() -> CardDefinition {
    let theirs = ControllerFilter::TargetPlayer(0);
    CardDefinition::creature(KUROKI_THIEF_OF_TALENTS, "Kuroki, Thief of Talents", "{4}{B}", &["Spirit"], 4, 4)
        .legendary()
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::opponent()],
                Effect::PayOrElse {
                    payer: PlayerRef::Target(0),
                    cost: ResolutionCost::Perform {
                        effect: Box::new(Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(4),
                        }),
                        payable: None,
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::look_at_hand(theirs),
                        Effect::CastAnyNumber {
                            what: Objects::Matching(ObjectFilter::card_in_hand().controlled_by(theirs)),
                            free: true,
                            max: Some(1),
                            play_lands: false,
                            spells: None,
                            max_total_mana_value: None,
                            exiled_instead_of_graveyard: false,
                        },
                    ]))),
                    otherwise: Some(Box::new(Effect::plus_one_counters_on_self(2))),
                },
            )
            .with_text("At the beginning of your end step, target opponent may draw four cards. If they do, look at that player's hand and you may cast a spell from their hand without paying its mana cost. If they don't, put two +1/+1 counters on Kuroki."),
        )
}
