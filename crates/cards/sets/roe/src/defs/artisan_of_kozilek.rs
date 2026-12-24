use crate::helpers::*;
use crate::ids::ARTISAN_OF_KOZILEK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Artisan of Kozilek: When you cast this spell, you may return target creature card from your graveyard to the battlefield.
// Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of their choice.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARTISAN_OF_KOZILEK,
        "Artisan of Kozilek",
        "{9}",
        &["Eldrazi"],
        10,
        9,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::Optional {
                effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))),
            },
        )
        .with_text("When you cast this spell, you may return target creature card from your graveyard to the battlefield."),
    )
    .with_ability(Ability::annihilator(2))
}
