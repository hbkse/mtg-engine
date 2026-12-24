use crate::helpers::*;
use crate::ids::KAMI_OF_THE_PAINTED_ROAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Kami of the Painted Road: Whenever you cast a Spirit or Arcane spell, this creature gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAMI_OF_THE_PAINTED_ROAD, "Kami of the Painted Road", "{4}{W}", &["Spirit"], 3, 3)
.with_ability(Ability::triggered(you_cast_spirit_or_arcane(), vec![], Effect::seq(vec![
                Effect::ChooseColor,
                // Rules 608.2d / 611.2c: the chosen color is fixed into the
                // granted protection (702.16a).
                Effect::gain_ability(
                    Objects::This,
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ])).with_text("Whenever you cast a Spirit or Arcane spell, this creature gains protection from the color of your choice until end of turn."))
}
