use crate::ids::CENTER_SOUL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Center Soul: Target creature you control gains protection from the color of your choice until end of turn.
// Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of your next upkeep, you may cast this card from exile without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CENTER_SOUL, "Center Soul", "{1}{W}")
        .with_keywords(&[Keyword::Rebound])
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::ChooseColor,
                // Rules 608.2d / 611.2c: the chosen color is fixed into the
                // granted protection (702.16a).
                Effect::gain_ability(
                    Objects::Target(0),
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ),
            ]),
        )
}
