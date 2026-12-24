use crate::ids::PLANETARY_ANNIHILATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Planetary Annihilation: Each player chooses six lands they control, then sacrifices the rest. Planetary Annihilation deals 6 damage to each creature.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::sorcery(
        PLANETARY_ANNIHILATION,
        "Planetary Annihilation",
        "{3}{R}{R}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            // Rules 608.2e, 101.4: the choices in turn order, then the lands
            // are sacrificed at the same time.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: lands().controlled_by_that_player(),
                    count: Amount::Fixed(6),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::its_controller_sacrifices(Objects::Matching(
                lands().other_than(Objects::named("chosen")),
            )),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(6),
            },
        ]),
    )
}
