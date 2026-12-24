use crate::ids::DO_OR_DIE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Do or Die: Separate all creatures target player controls into two piles. Destroy all creatures in the pile of that player's choice. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DO_OR_DIE, "Do or Die", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // Rules 700.3 / 700.3c / 608.2d: you separate them; that player
            // chooses a pile.
            Effect::separate_piles(
                CardSource::Matching(ObjectFilter::creature().controlled_by_target(0)),
                PlayerRef::Target(0),
                CardDestination::Stay,
                CardDestination::Stay,
            )
            .named("pile"),
            Effect::destroy_no_regeneration(Objects::named("pile")),
        ]),
    )
}
