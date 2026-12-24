use crate::helpers::*;
use crate::ids::BORG_INCURSION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Borg Incursion: Create two 1/1 colorless Borg artifact creature tokens, then artifact creatures you control gain protection from the color of your choice until end of turn. (They can't be blocked, targeted, dealt damage, enchanted, or equipped by anything of that color.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BORG_INCURSION, "Borg Incursion", "{2}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("trc", token_ids::BORG), 2),
            Effect::ChooseColor,
            // Rules 611.2c / 702.16a: the artifact creatures you control by
            // now, the tokens among them; the color is fixed into what each
            // gains.
            Effect::gain_ability(
                Objects::Matching(
                    creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
                ),
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
            ),
        ]),
    )
}
