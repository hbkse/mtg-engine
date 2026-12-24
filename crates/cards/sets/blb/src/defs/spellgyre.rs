use crate::ids::SPELLGYRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Spellgyre: Choose one —
// • Counter target spell.
// • Surveil 2, then draw two cards. (To surveil 2, look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPELLGYRE, "Spellgyre", "{2}{U}{U}").modal(vec![
        (vec![TargetSpec::spell()], Effect::counter(0)),
        (
            vec![],
            Effect::seq(vec![Effect::surveil(2), Effect::draw(2)]),
        ),
    ])
}
