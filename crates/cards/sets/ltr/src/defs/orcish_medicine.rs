use crate::ids::ORCISH_MEDICINE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Orcish Medicine: Target creature gains your choice of lifelink or indestructible until end of turn.
// Amass Orcs 1. (Put a +1/+1 counter on an Army you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army creature token first.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ORCISH_MEDICINE, "Orcish Medicine", "{1}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::ChoiceOf(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ]),
            Effect::amass_you("Orc", 1),
        ]),
    )
}
