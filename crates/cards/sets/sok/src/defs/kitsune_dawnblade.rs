use crate::ids::KITSUNE_DAWNBLADE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Kitsune Dawnblade: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// When this creature enters, you may tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITSUNE_DAWNBLADE,
        "Kitsune Dawnblade",
        "{4}{W}",
        &["Fox", "Samurai"],
        2,
        3,
    )
    .with_ability(Ability::bushido(1))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::Tap(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may tap target creature."),
    )
}
