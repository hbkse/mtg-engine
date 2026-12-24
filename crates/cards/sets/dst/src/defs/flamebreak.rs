use crate::ids::FLAMEBREAK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Flamebreak: Flamebreak deals 3 damage to each creature without flying and each player. Creatures dealt damage this way can't be regenerated this turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAMEBREAK, "Flamebreak", "{R}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::damage(
                3,
                DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
            )
            .named("damaged"),
            // Rule 120.3: the creatures the damage instruction dealt damage to.
            Effect::restrict(
                Objects::Matching(ObjectFilter::creature().among(Objects::named("damaged"))),
                Restriction::CantBeRegenerated,
            ),
        ]),
    )
}
