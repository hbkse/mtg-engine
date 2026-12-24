use crate::ids::SEHTS_TIGER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Seht's Tiger: Flash (You may cast this spell any time you could cast an instant.)
// When this creature enters, you gain protection from the color of your choice until end of turn. (You can't be targeted, dealt damage, or enchanted by anything of that color.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEHTS_TIGER, "Seht's Tiger", "{2}{W}{W}", &["Cat"], 3, 3)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::ChooseColor,
                // Rule 702.16: the chosen color is fixed into the protection.
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::you_have(
                    Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).chosen_color()),
                ))]),
            ]))
            .with_text("When this creature enters, you gain protection from the color of your choice until end of turn."),
        )
}
