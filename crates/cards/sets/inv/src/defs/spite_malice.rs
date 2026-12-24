use crate::ids::SPITE_MALICE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color::Black;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spite // Malice
// Spite ({3}{U}, Instant): Counter target noncreature spell.
// Malice ({3}{B}, Instant): Destroy target nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    let id = SPITE_MALICE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Spite", "{3}{U}")
            .spell(vec![TargetSpec::noncreature_spell()], Effect::counter(0)),
        CardDefinition::instant(id, "Malice", "{3}{B}").spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Black),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        ),
    )
}
