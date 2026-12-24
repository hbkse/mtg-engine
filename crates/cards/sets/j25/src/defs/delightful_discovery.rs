use crate::ids::DELIGHTFUL_DISCOVERY;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Delightful Discovery: This spell costs {1} less to cast for each spell your opponents have cast this turn.
// Scry 2, then draw two cards. (To scry 2, look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DELIGHTFUL_DISCOVERY, "Delightful Discovery", "{4}{U}")
        .with_ability(Ability::CostsLessBy(Amount::CountEvents {
            event: EventFilter::cast(Who::Opponent, ObjectFilter::spell()),
            window: Window::ThisTurn,
        }))
        .spell(vec![], Effect::seq(vec![Effect::scry(2), Effect::draw(2)]))
}
