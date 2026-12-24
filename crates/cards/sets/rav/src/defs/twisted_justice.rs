use crate::ids::TWISTED_JUSTICE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Twisted Justice: Target player sacrifices a creature of their choice. You draw cards equal to that creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TWISTED_JUSTICE, "Twisted Justice", "{4}{U}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Quantity {
                    of: Objects::named("sacrificed"),
                    what: Quantity::Power,
                },
            },
        ]),
    )
}
