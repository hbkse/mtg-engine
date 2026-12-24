use crate::ids::TEL_JILAD_DEFIANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tel-Jilad Defiance: Target creature gains protection from artifacts until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TEL_JILAD_DEFIANCE, "Tel-Jilad Defiance", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_ability(
                Objects::Target(0),
                Ability::ProtectionFrom(
                    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                ),
            ),
            Effect::draw(1),
        ]),
    )
}
