use crate::helpers::*;
use crate::ids::BLINDING_FOG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blinding Fog: Prevent all damage that would be dealt to creatures this turn. Creatures you control gain hexproof until end of turn. (They can't be the targets of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLINDING_FOG, "Blinding Fog", "{2}{G}").spell(
        vec![],
        Effect::seq(vec![
            // Rules 615.1a, 611.2c: for the rest of the turn, so creatures
            // that arrive later are covered too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: None,
                to: Some(ObjectFilter::creature()),
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Hexproof,
            ),
        ]),
    )
}
