use crate::helpers::*;
use crate::ids::OATH_OF_EORL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Oath of Eorl: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create two 1/1 white Human Soldier creature tokens.
// II — Create two 2/2 red Human Knight creature tokens with trample and haste.
// III — Put an indestructible counter on up to one target Human. You become the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::saga(OATH_OF_EORL, "Oath of Eorl", "{3}{R}{W}")
.with_ability(Ability::chapter(&[1], vec![], Effect::create_tokens(token("ltc", token_ids::HUMAN_SOLDIER_1_1_WHITE), 2)).with_text("I — Create two 1/1 white Human Soldier creature tokens."))
.with_ability(Ability::chapter(&[2], vec![], Effect::create_tokens(token("ltc", token_ids::HUMAN_KNIGHT_2_2_RED), 2)).with_text("II — Create two 2/2 red Human Knight creature tokens with trample and haste."))
.with_ability(Ability::chapter(&[3], vec![TargetSpec::object(ObjectFilter::permanent().subtype("Human")).optional()], Effect::seq(vec![
    put_counters(Objects::Target(0), named("indestructible"), 1),
    Effect::become_monarch(PlayerRef::Controller),
])).with_text("III — Put an indestructible counter on up to one target Human. You become the monarch."))
}
