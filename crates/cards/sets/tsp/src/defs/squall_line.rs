use crate::ids::SQUALL_LINE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Squall Line: Squall Line deals X damage to each creature with flying and each player.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SQUALL_LINE, "Squall Line", "{X}{G}{G}").spell(
        vec![],
        // Rule 120.4d: one instruction, all at once.
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Flying)),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::X,
        },
    )
}
