use crate::helpers::*;
use crate::ids::DUSK_DAWN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Dusk // Dawn
// Dusk ({2}{W}{W}, Sorcery): Destroy all creatures with power 3 or greater.
// Dawn ({3}{W}{W}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Return all creature cards with power 2 or less from your graveyard to your hand.
pub fn card() -> CardDefinition {
    let id = DUSK_DAWN;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Dusk", "{2}{W}{W}").spell(
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::creature().min_power(3))),
        ),
        CardDefinition::sorcery(id, "Dawn", "{3}{W}{W}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![],
                Effect::ReturnToHand(Objects::Matching(
                    creature_card_in_your_graveyard().max_power(2),
                )),
            ),
    )
}
