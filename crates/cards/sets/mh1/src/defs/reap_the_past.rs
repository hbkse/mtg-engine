use crate::ids::REAP_THE_PAST;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reap the Past: Return X cards at random from your graveyard to your hand. Exile Reap the Past.
pub fn card() -> CardDefinition {
    let yours = || ObjectFilter::card_in_graveyard().you_own();
    CardDefinition::sorcery(REAP_THE_PAST, "Reap the Past", "{X}{R}{G}").spell(
        vec![],
        Effect::seq(vec![
            // X cards at random, one after the other from those not chosen yet:
            // the same chances as all at once. All of them with fewer than X.
            Effect::Repeat {
                times: Amount::X,
                effect: Box::new(
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(yours().other_than(Objects::named("chosen"))),
                        filter: yours(),
                        count: 1,
                    }
                    .joining("chosen"),
                ),
            },
            Effect::ReturnToHand(Objects::named("chosen")),
            Effect::exile(Objects::This),
        ]),
    )
}
