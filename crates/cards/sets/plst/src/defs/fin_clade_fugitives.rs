use crate::ids::FIN_CLADE_FUGITIVES;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Fin-Clade Fugitives: This creature can't be blocked by creatures with power 2 or less.
// Encore {4}{G} ({4}{G}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIN_CLADE_FUGITIVES,
        "Fin-Clade Fugitives",
        "{5}{G}",
        &["Elf", "Salamander", "Rogue"],
        7,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_ability(Ability::encore("{4}{G}"))
}
