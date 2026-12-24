use crate::helpers::*;
use crate::ids::GLARECASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Glarecaster: Flying
// {5}{W}: The next time damage would be dealt to this creature and/or you this turn, that damage is dealt to any target instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLARECASTER,
        "Glarecaster",
        "{4}{W}{W}",
        &["Bird", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{5}{W}")],
            vec![TargetSpec::any_target()],
            DamageShield::to(DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::attached_self()),
                DamageTo::Players(PlayerRef::Controller),
            ]))
            .next_time()
            .redirect_to(DamageTo::Target(0))
            .effect(),
        )
        .with_text("{5}{W}: The next time damage would be dealt to this creature and/or you this turn, that damage is dealt to any target instead."),
    )
}
