use crate::ids::TY_LEE_CHI_BLOCKER;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::TargetSpec;

// Ty Lee, Chi Blocker: Flash
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// When Ty Lee enters, tap up to one target creature. It doesn't untap during its controller's untap step for as long as you control Ty Lee.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TY_LEE_CHI_BLOCKER,
        "Ty Lee, Chi Blocker",
        "{2}{U}",
        &["Human", "Performer", "Ally"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                // Rule 611.2b: the effect lasts while you control Ty Lee.
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::YouControlSource,
                    effect: Box::new(Effect::restrict(
                        Objects::Target(0),
                        Restriction::DoesntUntap,
                    )),
                },
            ]),
        )
        .with_text("When Ty Lee enters, tap up to one target creature. It doesn't untap during its controller's untap step for as long as you control Ty Lee."),
    )
}
