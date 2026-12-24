use crate::helpers::*;
use crate::ids::ASHAD_THE_LONE_CYBERMAN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Ashad, the Lone Cyberman: The first nonlegendary artifact spell you cast each turn has casualty 2. (As you cast it, you may sacrifice a creature with power 2 or greater. When you do, copy it. A copy of an artifact spell becomes a token.)
// Whenever you sacrifice another creature, put a +1/+1 counter on Ashad.
pub fn card() -> CardDefinition {
    let nonlegendary_artifact = || {
        ObjectFilter::spell()
            .with_type(CardType::Artifact)
            .not_supertype(Supertype::Legendary)
    };
    CardDefinition::creature(
        ASHAD_THE_LONE_CYBERMAN,
        "Ashad, the Lone Cyberman",
        "{1}{U}{B}{R}",
        &["Cyberman"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: nonlegendary_artifact().nth_among_spells_this_turn(1, nonlegendary_artifact()),
        ability: Box::new(Ability::casualty(2)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(creatures_you_control().other()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you sacrifice another creature, put a +1/+1 counter on Ashad."),
    )
}
