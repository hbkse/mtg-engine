use crate::helpers::*;
use crate::ids::THRASH_THREAT;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Thrash // Threat
// Thrash ({R/G}{R/G}, Instant): Target creature you control deals damage equal to its power to target creature or planeswalker you don't control.
// Threat ({2}{R}{G}, Sorcery): Create a 4/4 red and green Beast creature token with trample.
pub fn card() -> CardDefinition {
    let id = THRASH_THREAT;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Thrash", "{R/G}{R/G}").spell(
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Planeswalker])
                        .opponent_controls(),
                ),
            ],
            deals_its(0, 1, Quantity::Power),
        ),
        CardDefinition::sorcery(id, "Threat", "{2}{R}{G}").spell(
            vec![],
            Effect::create_tokens(token("rna", token_ids::BEAST_4_4_RED_GREEN), 1),
        ),
    )
}
