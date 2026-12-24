use crate::ids::GHIREDS_BELLIGERENCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;

// Ghired's Belligerence: Ghired's Belligerence deals X damage divided as you choose among any number of target creatures. Whenever a creature dealt damage this way dies this turn, populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GHIREDS_BELLIGERENCE, "Ghired's Belligerence", "{X}{R}{R}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![TargetSpec::creature().divided_x()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            }
            .named("damaged"),
            // Rule 603.7b: a delayed trigger, each time one of them dies this
            // turn, whatever kills it.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(
                    ObjectFilter::creature().among(Objects::named("damaged")),
                ))),
                Effect::populate(),
            ),
        ]),
    )
}
