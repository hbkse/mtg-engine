use crate::helpers::*;
use crate::ids::DECIMATOR_OF_THE_PROVINCES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;

// Decimator of the Provinces: Emerge {6}{G}{G}{G} (You may cast this spell by sacrificing a creature and paying the emerge cost reduced by that creature's mana value.)
// When you cast this spell, creatures you control get +2/+2 and gain trample until end of turn.
// Trample, haste
pub fn card() -> CardDefinition {
    CardDefinition::creature(DECIMATOR_OF_THE_PROVINCES, "Decimator of the Provinces", "{10}", &["Eldrazi", "Boar"], 7, 7)
    .with_ability(Ability::emerge("{6}{G}{G}{G}"))
    .with_ability(
        Ability::triggered(Trigger::you_cast_this_spell(), vec![], Effect::seq(vec![
                pump_team(2, 2),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
            ]))
            .with_text("When you cast this spell, creatures you control get +2/+2 and gain trample until end of turn."),
    )
    .with_keywords(&[Keyword::Trample, Keyword::Haste])
}
