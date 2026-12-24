use crate::helpers::*;
use crate::ids::POPULAR_EGOTIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Indestructible, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Popular Egotist: {1}{B}, Sacrifice another creature or enchantment: This creature gains indestructible until end of turn. Tap it. (Damage and effects that say "destroy" don't destroy it.)
// Whenever you sacrifice a permanent, target opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POPULAR_EGOTIST,
        "Popular Egotist",
        "{2}{B}",
        &["Human", "Rogue"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(
                    ObjectFilter::creature()
                        .with_type(CardType::Enchantment)
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Indestructible),
                Effect::Tap(Objects::This),
            ]),
        )
        .with_text("{1}{B}, Sacrifice another creature or enchantment: This creature gains indestructible until end of turn. Tap it."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control()),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                lose(1, PlayerRef::Target(0)),
                Effect::gain_life(1),
            ]),
        )
        .with_text("Whenever you sacrifice a permanent, target opponent loses 1 life and you gain 1 life."),
    )
}
