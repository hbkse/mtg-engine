use crate::ids::FAULT_LINE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fault Line: Fault Line deals X damage to each creature without flying and each player.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FAULT_LINE, "Fault Line", "{X}{R}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::X,
        },
    )
}
