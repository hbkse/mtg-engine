use crate::helpers::*;
use crate::ids::THUNDER_OF_HOOVES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Thunder of Hooves: Thunder of Hooves deals X damage to each creature without flying and each player, where X is the number of Beasts on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(THUNDER_OF_HOOVES, "Thunder of Hooves", "{3}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: number_of("Beast"),
        },
    )
}
